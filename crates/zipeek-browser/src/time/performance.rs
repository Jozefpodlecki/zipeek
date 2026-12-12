use futures::channel::oneshot;
use gloo::timers::callback::Timeout;
use web_sys::Performance;

#[derive(Clone, Debug, PartialEq)]
pub struct PerformanceClock(Performance);

impl PerformanceClock {
    pub fn new(performance: Performance) -> Self {
        Self(performance)
    }

    pub fn now_ms(&self) -> f64 {
        self.0.now()
    }
}

pub async fn yield_to_browser() {
    let (sender, receiver) = oneshot::channel();
    let timer = Timeout::new(0, move || {
        let _ = sender.send(());
    });
    let _ = receiver.await;
    drop(timer);
}
