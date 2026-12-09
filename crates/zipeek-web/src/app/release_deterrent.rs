use futures::future::{AbortHandle, Abortable};
use gloo::timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;
use web_sys::Document;
use zipeek_browser::release_deterrent::checkpoint;

const INTERVAL_MS: u32 = 5_000;

pub struct ReleaseDeterrent {
    abort: AbortHandle,
}

impl ReleaseDeterrent {
    pub fn start(document: Document) -> Self {
        let (abort, registration) = AbortHandle::new_pair();
        spawn_local(async move {
            let operation = async move {
                loop {
                    TimeoutFuture::new(INTERVAL_MS).await;
                    if !document.hidden() {
                        checkpoint();
                    }
                }
            };
            let _ = Abortable::new(operation, registration).await;
        });
        Self { abort }
    }
}

impl Drop for ReleaseDeterrent {
    fn drop(&mut self) {
        self.abort.abort();
    }
}
