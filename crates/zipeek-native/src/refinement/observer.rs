use super::{NativeRefinement, RunOptions};
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    error::Error,
    fs::{self, OpenOptions},
    io::Write,
    rc::Rc,
    time::Instant,
};
use zipeek_ai_client::{AiClientError, StreamUpdate};
use zipeek_ai_tools::{ToolSessionEvent, ToolSessionObserver};
use zipeek_db::refinement::{Claim, WorkerConfig};

pub struct InferenceObserver {
    pub observer: ToolSessionObserver,
    capture_error: Rc<RefCell<Option<String>>>,
}

impl InferenceObserver {
    pub fn new(
        worker: &NativeRefinement,
        config: &WorkerConfig,
        claim: &Claim,
        options: &RunOptions,
    ) -> Result<Self, AiClientError> {
        let capture_error = Rc::new(RefCell::new(None));
        let observer_worker = worker.clone();
        let capture = options.capture_directory.clone();
        if let Some(directory) = &capture {
            fs::create_dir_all(directory).map_err(|error| AiClientError::Message(error.to_string()))?;
        }
        let observer_error = capture_error.clone();
        let target = claim.target.clone();
        let attempt = claim.attempt;
        let model = config.model.clone();
        let phase = Cell::new(0_u8);
        let turn_started = Cell::new(Instant::now());
        let first_output = Cell::new(true);
        let captured_content = RefCell::new(String::new());
        let observer: ToolSessionObserver = Rc::new(move |event| {
            let captured = match event {
                ToolSessionEvent::Request { turn, mut payload } => {
                    phase.set(0);
                    turn_started.set(Instant::now());
                    first_output.set(true);
                    captured_content.borrow_mut().clear();
                    {
                        let mut control = observer_worker.control();
                        control.status.inference_turn = turn as u32;
                        control.status.time_to_first_visible_output_ms = None;
                        control.status.reasoning_chars = 0;
                        control.status.response_bytes = 0;
                    }
                    observer_worker.event(
                        "processing_prompt",
                        format!("Inference turn {turn}: awaiting first output"),
                    );
                    payload["model"] = json!(model);
                    Some((turn, "request", payload))
                }
                ToolSessionEvent::Update(update) => {
                    let (next, stage) = {
                        let mut control = observer_worker.control();
                        if first_output.replace(false) {
                            control.status.time_to_first_visible_output_ms = Some(
                                turn_started
                                    .get()
                                    .elapsed()
                                    .as_millis()
                                    .min(u64::MAX as u128) as u64,
                            );
                        }
                        match update {
                            StreamUpdate::Reasoning { received_chars } => {
                                control.status.reasoning_chars = received_chars;
                                (1, "generating_reasoning")
                            }
                            StreamUpdate::Content(text) => {
                                if capture.is_some() {
                                    captured_content.borrow_mut().push_str(&text);
                                }
                                control.status.response_bytes =
                                    control.status.response_bytes.saturating_add(text.len());
                                (2, "generating_response")
                            }
                        }
                    };
                    if phase.replace(next) != next {
                        observer_worker.event(stage, "Receiving model output");
                    }
                    None
                }
                ToolSessionEvent::Response { turn, mut payload } => {
                    if payload.get("error_class").is_some() && capture.is_some() {
                        payload["partial_content"] = json!(&*captured_content.borrow());
                    }
                    Some((turn, "response", payload))
                }
            };
            if let (Some(directory), Some((turn, kind, payload))) = (&capture, captured) {
                let path = directory.join(format!(
                    "{}-attempt-{attempt}-turn-{turn}-{kind}.json",
                    target.replace(':', "-")
                ));
                let result = (|| -> Result<(), Box<dyn Error>> {
                    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
                    file.write_all(&serde_json::to_vec_pretty(&payload)?)?;
                    Ok(())
                })();
                if let Err(error) = result {
                    *observer_error.borrow_mut() = Some(error.to_string());
                }
            }
        });
        Ok(Self { observer, capture_error })
    }

    pub fn check_capture(&self) -> Result<(), AiClientError> {
        if let Some(error) = self.capture_error.borrow_mut().take() {
            return Err(AiClientError::Message(format!("Diagnostic capture failed: {error}")));
        }
        Ok(())
    }
}
