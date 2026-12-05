use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    rc::Rc,
};

use futures::{
    FutureExt,
    channel::oneshot,
    future::{LocalBoxFuture, Shared},
};
use js_sys::{Array, JSON};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    Blob, BlobPropertyBag, Document, Event, MessageEvent, Url, Window, Worker, WorkerOptions,
    WorkerType,
};
use zipeek_pedagogy::worker_wire::{
    RequestId, WorkerCommand, WorkerFailure, WorkerMessage, WorkerOutput, WorkerRequest,
    WorkerResponse,
};

const REQUEST_TIMEOUT_MS: i32 = 60_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerClientError {
    Unavailable(String),
    Closed,
    TimedOut,
    WorkerFailed,
    InvalidResponse,
    SendFailed(String),
    Remote(WorkerFailure),
}

impl fmt::Display for WorkerClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(message) => write!(formatter, "Worker unavailable: {message}"),
            Self::Closed => formatter.write_str("Worker connection closed"),
            Self::TimedOut => formatter.write_str("Worker request timed out"),
            Self::WorkerFailed => formatter.write_str("Worker execution failed"),
            Self::InvalidResponse => formatter.write_str("Invalid worker response"),
            Self::SendFailed(message) => write!(formatter, "Worker request failed: {message}"),
            Self::Remote(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for WorkerClientError {}

type RequestResult = Result<WorkerOutput, WorkerClientError>;
type ReadyResult = Result<(), WorkerClientError>;
type Readiness = Shared<LocalBoxFuture<'static, ReadyResult>>;

struct BootstrapUrl(String);

impl Drop for BootstrapUrl {
    fn drop(&mut self) {
        let _ = Url::revoke_object_url(&self.0);
    }
}

struct Startup {
    ready: oneshot::Sender<ReadyResult>,
    _url: BootstrapUrl,
}

enum Lifecycle {
    Starting(Startup),
    Ready,
    Closed(WorkerClientError),
}

struct ClientState {
    lifecycle: RefCell<Lifecycle>,
    next_id: Cell<u32>,
    pending: RefCell<HashMap<RequestId, oneshot::Sender<RequestResult>>>,
}

impl ClientState {
    fn failure(&self) -> Option<WorkerClientError> {
        match &*self.lifecycle.borrow() {
            Lifecycle::Closed(error) => Some(error.clone()),
            _ => None,
        }
    }

    fn mark_ready(&self) {
        let startup = {
            let mut lifecycle = self.lifecycle.borrow_mut();
            if !matches!(&*lifecycle, Lifecycle::Starting(_)) {
                return;
            }
            std::mem::replace(&mut *lifecycle, Lifecycle::Ready)
        };
        if let Lifecycle::Starting(startup) = startup {
            let _ = startup.ready.send(Ok(()));
        }
    }

    fn close(&self, worker: &Worker, error: WorkerClientError) {
        let previous = {
            let mut lifecycle = self.lifecycle.borrow_mut();
            if matches!(&*lifecycle, Lifecycle::Closed(_)) {
                return;
            }
            std::mem::replace(&mut *lifecycle, Lifecycle::Closed(error.clone()))
        };
        worker.terminate();
        if let Lifecycle::Starting(startup) = previous {
            let _ = startup.ready.send(Err(error.clone()));
        }
        let pending = std::mem::take(&mut *self.pending.borrow_mut());
        for sender in pending.into_values() {
            let _ = sender.send(Err(error.clone()));
        }
    }

    fn receive(&self, worker: &Worker, response: WorkerResponse) {
        let Some(id) = response.correlation_id else {
            self.close(worker, WorkerClientError::InvalidResponse);
            return;
        };
        let sender = self.pending.borrow_mut().remove(&id);
        if let Some(sender) = sender {
            let _ = sender.send(response.outcome.map_err(WorkerClientError::Remote));
        }
    }

    fn allocate_id(&self) -> Result<RequestId, WorkerClientError> {
        let next = self.next_id.get().checked_add(1).ok_or_else(|| {
            WorkerClientError::SendFailed("Worker request identifiers exhausted".into())
        })?;
        self.next_id.set(next);
        Ok(RequestId(next))
    }
}

struct RequestGuard {
    state: Rc<ClientState>,
    id: RequestId,
    window: Window,
    timer: i32,
    _timeout: Closure<dyn FnMut()>,
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.timer);
        self.state.pending.borrow_mut().remove(&self.id);
    }
}

struct WorkerConnection {
    worker: Worker,
    window: Window,
    state: Rc<ClientState>,
    readiness: Readiness,
    _message: Closure<dyn FnMut(MessageEvent)>,
    _error: Closure<dyn FnMut(Event)>,
    _message_error: Closure<dyn FnMut(Event)>,
}

impl Drop for WorkerConnection {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.set_onmessageerror(None);
        self.state.close(&self.worker, WorkerClientError::Closed);
    }
}

#[derive(Clone)]
pub struct PedagogyWorker(Rc<WorkerConnection>);

fn create_worker(document: &Document) -> Result<(Worker, BootstrapUrl), JsValue> {
    let base = document
        .base_uri()?
        .ok_or_else(|| JsValue::from_str("document base URI unavailable"))?;
    let module = Url::new_with_base("pedagogy-worker/pedagogy_wasm.js", &base)?;
    let literal = JSON::stringify(&JsValue::from_str(&module.href()))?
        .as_string()
        .ok_or_else(|| JsValue::from_str("worker module URL serialization failed"))?;
    let source = format!("import init from {literal}; await init();");
    let parts = Array::new();
    parts.push(&JsValue::from_str(&source));
    let properties = BlobPropertyBag::new();
    properties.set_type("text/javascript");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &properties)?;
    let url = BootstrapUrl(Url::create_object_url_with_blob(&blob)?);
    let options = WorkerOptions::new();
    options.set_type(WorkerType::Module);
    let worker = Worker::new_with_options(&url.0, &options)?;
    Ok((worker, url))
}

impl PedagogyWorker {
    pub fn new(window: &Window, document: &Document) -> Result<Self, WorkerClientError> {
        let (worker, url) = create_worker(document)
            .map_err(|error| WorkerClientError::Unavailable(format!("{error:?}")))?;
        let (ready, receiver) = oneshot::channel();
        let state = Rc::new(ClientState {
            lifecycle: RefCell::new(Lifecycle::Starting(Startup { ready, _url: url })),
            next_id: Cell::new(0),
            pending: RefCell::new(HashMap::new()),
        });
        let readiness = async move { receiver.await.unwrap_or(Err(WorkerClientError::Closed)) }
            .boxed_local()
            .shared();
        let on_message = {
            let state = state.clone();
            let worker = worker.clone();
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                match serde_wasm_bindgen::from_value::<WorkerMessage>(event.data()) {
                    Ok(WorkerMessage::Ready) => state.mark_ready(),
                    Ok(WorkerMessage::Response(response)) => state.receive(&worker, response),
                    Err(_) => state.close(&worker, WorkerClientError::InvalidResponse),
                }
            })
        };
        let on_error = {
            let state = state.clone();
            let worker = worker.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| {
                state.close(&worker, WorkerClientError::WorkerFailed)
            })
        };
        let on_message_error = {
            let state = state.clone();
            let worker = worker.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| {
                state.close(&worker, WorkerClientError::InvalidResponse)
            })
        };
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        worker.set_onmessageerror(Some(on_message_error.as_ref().unchecked_ref()));
        Ok(Self(Rc::new(WorkerConnection {
            worker,
            window: window.clone(),
            state,
            readiness,
            _message: on_message,
            _error: on_error,
            _message_error: on_message_error,
        })))
    }

    pub fn close(&self) {
        self.0
            .state
            .close(&self.0.worker, WorkerClientError::Closed);
    }

    pub fn is_closed(&self) -> bool {
        self.0.state.failure().is_some()
    }

    pub async fn request(&self, command: WorkerCommand) -> RequestResult {
        let connection = &self.0;
        let state = &connection.state;
        if let Some(error) = state.failure() {
            return Err(error);
        }
        let id = state.allocate_id()?;
        let message = serde_wasm_bindgen::to_value(&WorkerRequest {
            correlation_id: id,
            command,
        })
        .map_err(|error| WorkerClientError::SendFailed(error.to_string()))?;
        let (sender, receiver) = oneshot::channel();
        let timeout = {
            let state = state.clone();
            let worker = connection.worker.clone();
            Closure::<dyn FnMut()>::new(move || state.close(&worker, WorkerClientError::TimedOut))
        };
        let timer = connection
            .window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                timeout.as_ref().unchecked_ref(),
                REQUEST_TIMEOUT_MS,
            )
            .map_err(|error| WorkerClientError::SendFailed(format!("{error:?}")))?;
        state.pending.borrow_mut().insert(id, sender);
        let _guard = RequestGuard {
            state: state.clone(),
            id,
            window: connection.window.clone(),
            timer,
            _timeout: timeout,
        };
        connection.readiness.clone().await?;
        if let Some(error) = state.failure() {
            return Err(error);
        }
        connection
            .worker
            .post_message(&message)
            .map_err(|error| WorkerClientError::SendFailed(format!("{error:?}")))?;
        receiver.await.map_err(|_| WorkerClientError::Closed)?
    }

    pub async fn health(&self) -> Result<(), WorkerClientError> {
        match self.request(WorkerCommand::GetHealth).await? {
            WorkerOutput::Healthy => Ok(()),
            _ => Err(WorkerClientError::InvalidResponse),
        }
    }
}
