use std::{cell::RefCell, future::Future, rc::Rc};

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::{operations::RequestScope, speech::*};
use zipeek_browser::local_speech;

use crate::shared::request_lifecycle::use_request_scope;
use zipeek_services::speech::*;

#[derive(Clone, PartialEq)]
pub(super) enum CheckState<T> {
    Idle,
    Running,
    Finished(Result<T, String>),
}

impl<T> CheckState<T> {
    pub(super) fn running(&self) -> bool {
        matches!(self, Self::Running)
    }
}

#[derive(Clone)]
pub(super) struct RecordingChecks {
    scope: RequestScope,
    active: Rc<RefCell<Option<AbortHandle>>>,
    pub transcript: UseStateHandle<CheckState<String>>,
    pub acoustic: UseStateHandle<CheckState<AcousticComparison>>,
    pub assessment: UseStateHandle<CheckState<PronunciationAssessment>>,
}

#[hook]
pub(super) fn use_recording_checks() -> RecordingChecks {
    let scope = use_request_scope();
    let active = use_mut_ref(|| None::<AbortHandle>);
    let transcript = use_state_eq(|| CheckState::Idle);
    let acoustic = use_state_eq(|| CheckState::Idle);
    let assessment = use_state_eq(|| CheckState::Idle);
    {
        let scope = scope.clone();
        let active = active.clone();
        use_effect_with((), move |_| {
            move || {
                scope.invalidate();
                if let Some(abort) = active.borrow_mut().take() {
                    abort.abort();
                }
            }
        });
    }
    RecordingChecks {
        scope,
        active,
        transcript,
        acoustic,
        assessment,
    }
}

impl RecordingChecks {
    pub(super) fn busy(&self) -> bool {
        self.transcript.running() || self.acoustic.running() || self.assessment.running()
    }

    pub(super) fn reset(&self) {
        self.scope.invalidate();
        if let Some(abort) = self.active.borrow_mut().take() {
            abort.abort();
        }
        self.transcript.set(CheckState::Idle);
        self.acoustic.set(CheckState::Idle);
        self.assessment.set(CheckState::Idle);
    }

    pub(super) fn transcribe(&self, speech: SpeechService, url: String) {
        if url.is_empty() {
            return;
        }
        self.run(self.transcript.clone(), async move {
            speech
                .stt_provider(SpeechOperation::RecordedAudio)
                .await
                .map_err(|error| error.to_string())?;
            local_speech::transcribe_recording(&url)
                .await
                .map_err(js_error)
        });
    }

    pub(super) fn assess(
        &self,
        speech: SpeechService,
        url: String,
        target: PronunciationRequest,
        reference: Option<PreparedPronunciation>,
    ) {
        if url.is_empty() {
            return;
        }
        self.run(self.assessment.clone(), async move {
            speech
                .assess_pronunciation(&url, &target, reference)
                .await
                .map_err(|error| error.to_string())
        });
    }

    pub(super) fn analyze(
        &self,
        speech: SpeechService,
        url: String,
        target: Option<PronunciationRequest>,
        reference: Option<PreparedPronunciation>,
    ) {
        if url.is_empty() {
            return;
        }
        self.run(self.acoustic.clone(), async move {
            speech
                .compare_recording_pitch(&url, target.as_ref(), reference)
                .await
                .map_err(|error| error.to_string())
        });
    }

    fn run<T, F>(&self, state: UseStateHandle<CheckState<T>>, operation: F)
    where
        T: Clone + PartialEq + 'static,
        F: Future<Output = Result<T, String>> + 'static,
    {
        let Some(ticket) = self.scope.try_begin() else {
            return;
        };
        let (abort, registration) = AbortHandle::new_pair();
        *self.active.borrow_mut() = Some(abort);
        state.set(CheckState::Running);
        let active = self.active.clone();
        spawn_local(async move {
            let result = Abortable::new(operation, registration).await;
            if ticket.complete() {
                active.borrow_mut().take();
                state.set(match result {
                    Ok(value) => CheckState::Finished(value),
                    Err(_) => CheckState::Idle,
                });
            }
        });
    }
}

fn js_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
