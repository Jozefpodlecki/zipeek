use futures::future::LocalBoxFuture;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::JsValue;

pub trait PlaybackOwnership {
    fn reserve(&self) -> LocalBoxFuture<'static, Result<u64, JsValue>>;
    fn validate(&self, sequence: u64) -> LocalBoxFuture<'static, Result<bool, JsValue>>;
}

struct Registration {
    sequence: u64,
    stop: Box<dyn Fn()>,
}

pub struct PlaybackRegistration(Rc<Registration>);

impl Drop for PlaybackRegistration {
    fn drop(&mut self) {
        PLAYBACK.with(|current| {
            current
                .borrow_mut()
                .retain(|entry| entry.as_ptr() != Rc::as_ptr(&self.0) && entry.strong_count() > 0)
        });
    }
}

thread_local! {
    static OWNER: RefCell<Option<Rc<dyn PlaybackOwnership>>> = const { RefCell::new(None) };
    static LOCAL_SEQUENCE: Cell<u64> = const { Cell::new(0) };
    static PLAYBACK: RefCell<Vec<Weak<Registration>>> = const { RefCell::new(Vec::new()) };
}

pub fn configure_playback_ownership(owner: Rc<dyn PlaybackOwnership>) {
    OWNER.with(|current| *current.borrow_mut() = Some(owner));
}

pub fn stop_before(sequence: u64) {
    let registered = PLAYBACK.with(|current| {
        let mut current = current.borrow_mut();
        current.retain(|entry| entry.strong_count() > 0);
        current
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|entry| entry.sequence < sequence)
            .collect::<Vec<_>>()
    });
    for registration in registered {
        (registration.stop)();
    }
}

pub fn register_playback(sequence: u64, stop: impl Fn() + 'static) -> PlaybackRegistration {
    let registration = Rc::new(Registration {
        sequence,
        stop: Box::new(stop),
    });
    PLAYBACK.with(|current| current.borrow_mut().push(Rc::downgrade(&registration)));
    PlaybackRegistration(registration)
}

pub async fn reserve_playback() -> Result<u64, JsValue> {
    stop_before(u64::MAX);
    let owner = OWNER.with(|current| current.borrow().clone());
    if let Some(owner) = owner {
        return owner.reserve().await;
    }
    LOCAL_SEQUENCE.with(|current| {
        let next = current
            .get()
            .checked_add(1)
            .ok_or_else(|| JsValue::from_str("Playback identity exhausted"))?;
        current.set(next);
        Ok(next)
    })
}

pub async fn playback_is_current(sequence: u64) -> Result<bool, JsValue> {
    let owner = OWNER.with(|current| current.borrow().clone());
    match owner {
        Some(owner) => owner.validate(sequence).await,
        None => Ok(LOCAL_SEQUENCE.with(|current| current.get() == sequence)),
    }
}

pub fn playback_cancelled() -> JsValue {
    let error = js_sys::Error::new("Playback was superseded");
    error.set_name("AbortError");
    error.into()
}

pub fn playback_was_cancelled(error: &JsValue) -> bool {
    use wasm_bindgen::JsCast;
    error
        .dyn_ref::<js_sys::Error>()
        .is_some_and(|error| error.name() == "AbortError")
}
