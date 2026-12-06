use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};
use wasm_bindgen_futures::spawn_local;

type Job = Pin<Box<dyn Future<Output = ()>>>;

#[derive(Default)]
pub struct LatestRequestQueue {
    pending: Option<Job>,
    running: bool,
}

impl LatestRequestQueue {
    pub fn submit(queue: Rc<RefCell<Self>>, job: impl Future<Output = ()> + 'static) {
        {
            let mut state = queue.borrow_mut();
            state.pending = Some(Box::pin(job));
            if state.running {
                return;
            }
            state.running = true;
        }
        spawn_local(async move {
            loop {
                let job = {
                    let mut state = queue.borrow_mut();
                    match state.pending.take() {
                        Some(job) => job,
                        None => {
                            state.running = false;
                            break;
                        }
                    }
                };
                job.await;
            }
        });
    }
}
