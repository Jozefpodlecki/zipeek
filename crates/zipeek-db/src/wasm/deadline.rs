use std::future::Future;

use futures::channel::oneshot;
use futures::future::{Either, select};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::Window;

use super::{DbError, DuckDbError, error::js_error};

struct DeadlineTimer {
    window: Window,
    handle: i32,
    _callback: Closure<dyn FnMut()>,
}

impl Drop for DeadlineTimer {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.handle);
    }
}

pub async fn with_deadline<T, F>(
    window: &Window,
    milliseconds: i32,
    operation: &'static str,
    task: F,
) -> Result<T, DbError>
where
    F: Future<Output = Result<T, DbError>>,
{
    let (signal, timeout) = oneshot::channel::<()>();
    let mut signal = Some(signal);
    let callback = Closure::<dyn FnMut()>::new(move || {
        if let Some(signal) = signal.take() {
            let _ = signal.send(());
        }
    });
    let handle = window
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            milliseconds,
        )
        .map_err(|error| js_error("Scheduling database deadline", error))?;
    let _timer = DeadlineTimer {
        window: window.clone(),
        handle,
        _callback: callback,
    };
    futures::pin_mut!(task);
    futures::pin_mut!(timeout);
    match select(task, timeout).await {
        Either::Left((result, _)) => result,
        Either::Right((_, _)) => {
            Err(DuckDbError::Timeout(format!("{operation} exceeded {milliseconds} ms")).into())
        }
    }
}

pub async fn yield_to_browser(window: &Window) -> Result<(), DbError> {
    let (signal, wait) = oneshot::channel::<()>();
    let mut signal = Some(signal);
    let callback = Closure::<dyn FnMut()>::new(move || {
        if let Some(signal) = signal.take() {
            let _ = signal.send(());
        }
    });
    let handle = window
        .set_timeout_with_callback_and_timeout_and_arguments_0(callback.as_ref().unchecked_ref(), 0)
        .map_err(|error| js_error("Scheduling browser yield", error))?;
    let _timer = DeadlineTimer {
        window: window.clone(),
        handle,
        _callback: callback,
    };
    wait.await
        .map_err(|_| DbError::Decode("Browser yield cancelled".into()))
}
