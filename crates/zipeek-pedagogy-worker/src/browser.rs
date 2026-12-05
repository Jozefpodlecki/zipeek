use js_sys::global;
use wasm_bindgen::{JsCast, closure::Closure, prelude::*};
use web_sys::console::error_1;
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};

use super::runtime::handle;
use serde::{Deserialize, Serialize};
use zipeek_pedagogy::worker_wire::{
    RequestId, WorkerFailure, WorkerMessage, WorkerRequest, WorkerResponse,
};

fn respond(scope: &DedicatedWorkerGlobalScope, data: JsValue) {
    #[derive(Deserialize)]
    struct CorrelationProbe {
        correlation_id: Option<RequestId>,
    }
    let reply = match serde_wasm_bindgen::from_value::<WorkerRequest>(data.clone()) {
        Ok(request) => handle(request),
        Err(error) => WorkerResponse {
            correlation_id: serde_wasm_bindgen::from_value::<CorrelationProbe>(data)
                .ok()
                .and_then(|probe| probe.correlation_id),
            outcome: Err(WorkerFailure::InvalidRequest(format!(
                "Invalid worker request: {error}"
            ))),
        },
    };
    match WorkerMessage::Response(reply)
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
    {
        Ok(value) => {
            if let Err(error) = scope.post_message(&value) {
                error_1(&error);
            }
        }
        Err(error) => error_1(&JsValue::from_str(&format!(
            "could not encode worker response: {error}"
        ))),
    }
}

#[wasm_bindgen(start)]
pub fn start_worker() -> Result<(), JsValue> {
    let scope: DedicatedWorkerGlobalScope = global().dyn_into()?;
    let event_scope = scope.clone();
    let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        respond(&event_scope, event.data());
    });
    scope.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();
    let ready = serde_wasm_bindgen::to_value(&WorkerMessage::Ready)
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    scope.post_message(&ready)
}
