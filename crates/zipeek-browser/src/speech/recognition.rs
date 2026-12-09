use futures::channel::oneshot;
use js_sys::{Array, Function, Reflect};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    DomException, Event, SpeechRecognition, SpeechRecognitionError, SpeechRecognitionErrorCode,
    SpeechRecognitionEvent, Window,
};

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum RecognitionError {
    #[error("Microphone permission was denied")]
    PermissionDenied,
    #[error("Speech recognition was cancelled")]
    Cancelled,
    #[error("No speech was recognized; try speaking again")]
    NoSpeech,
    #[error("Browser speech recognition is unavailable")]
    Unavailable,
    #[error("Browser speech recognition failed: {0}")]
    Failed(String),
    #[error("Browser speech recognition failed: {0:?}")]
    Recognition(SpeechRecognitionErrorCode),
}

fn failed(error: JsValue) -> RecognitionError {
    match error
        .dyn_ref::<DomException>()
        .map(DomException::name)
        .as_deref()
    {
        Some("NotAllowedError" | "SecurityError") => RecognitionError::PermissionDenied,
        Some("AbortError") => RecognitionError::Cancelled,
        _ => RecognitionError::Failed(format!("{error:?}")),
    }
}

fn constructor(window: &Window) -> Result<Function, RecognitionError> {
    for name in ["SpeechRecognition", "webkitSpeechRecognition"] {
        let candidate = Reflect::get(window.as_ref(), &JsValue::from_str(name)).map_err(failed)?;
        if candidate.is_function() {
            return Ok(candidate.unchecked_into());
        }
    }
    Err(RecognitionError::Unavailable)
}

pub fn available(window: &Window) -> bool {
    match constructor(window) {
        Ok(_) => true,
        Err(RecognitionError::Unavailable) => false,
        Err(error) => {
            log::warn!("Cannot detect browser speech recognition: {error}");
            false
        }
    }
}

type Completion = Result<String, RecognitionError>;
type Outcome = Rc<RefCell<Option<oneshot::Sender<Completion>>>>;

fn complete(outcome: &Outcome, result: Completion) {
    if let Some(sender) = outcome.borrow_mut().take() {
        let _ = sender.send(result);
    }
}

fn transcription(event: &SpeechRecognitionEvent) -> Completion {
    event
        .results()
        .and_then(|results| results.get(0))
        .and_then(|result| result.get(0))
        .map(|alternative| alternative.transcript())
        .filter(|text| !text.trim().is_empty())
        .ok_or(RecognitionError::NoSpeech)
}

pub struct BrowserRecognition {
    recognition: SpeechRecognition,
    outcome: Outcome,
    _on_result: Closure<dyn FnMut(SpeechRecognitionEvent)>,
    _on_error: Closure<dyn FnMut(SpeechRecognitionError)>,
    _on_end: Closure<dyn FnMut(Event)>,
}

impl BrowserRecognition {
    pub fn start(
        window: &Window,
        language: &str,
        sender: oneshot::Sender<Completion>,
    ) -> Result<Self, RecognitionError> {
        let constructor = constructor(window)?;
        let recognition: SpeechRecognition = Reflect::construct(&constructor, &Array::new())
            .map_err(failed)?
            .unchecked_into();
        recognition.set_lang(language);
        recognition.set_interim_results(false);
        recognition.set_continuous(false).map_err(failed)?;
        let outcome = Rc::new(RefCell::new(Some(sender)));
        let result_outcome = outcome.clone();
        let on_result = Closure::<dyn FnMut(SpeechRecognitionEvent)>::new(move |event| {
            complete(&result_outcome, transcription(&event));
        });
        let error_outcome = outcome.clone();
        let on_error = Closure::<dyn FnMut(SpeechRecognitionError)>::new(
            move |event: SpeechRecognitionError| {
                let error = match event.error() {
                    SpeechRecognitionErrorCode::NotAllowed
                    | SpeechRecognitionErrorCode::ServiceNotAllowed => {
                        RecognitionError::PermissionDenied
                    }
                    SpeechRecognitionErrorCode::Aborted => RecognitionError::Cancelled,
                    SpeechRecognitionErrorCode::NoSpeech => RecognitionError::NoSpeech,
                    code => RecognitionError::Recognition(code),
                };
                complete(&error_outcome, Err(error));
            },
        );
        let end_outcome = outcome.clone();
        let on_end = Closure::<dyn FnMut(Event)>::new(move |_| {
            complete(&end_outcome, Err(RecognitionError::NoSpeech));
        });
        let session = Self {
            recognition,
            outcome,
            _on_result: on_result,
            _on_error: on_error,
            _on_end: on_end,
        };
        session
            .recognition
            .set_onresult(Some(session._on_result.as_ref().unchecked_ref()));
        session
            .recognition
            .set_onerror(Some(session._on_error.as_ref().unchecked_ref()));
        session
            .recognition
            .set_onend(Some(session._on_end.as_ref().unchecked_ref()));
        session.recognition.start().map_err(failed)?;
        Ok(session)
    }
}

impl Drop for BrowserRecognition {
    fn drop(&mut self) {
        self.recognition.set_onresult(None);
        self.recognition.set_onerror(None);
        self.recognition.set_onend(None);
        complete(&self.outcome, Err(RecognitionError::Cancelled));
        self.recognition.abort();
    }
}
