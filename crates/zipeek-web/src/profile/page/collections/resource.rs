use std::{cell::Cell, future::Future, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

pub enum CollectionResource<T, E> {
    Loading,
    Ready(Rc<T>),
    Failed(Rc<E>),
}

#[hook]
pub fn use_collection_resource<D, T, E, F, Fut>(
    dependency: D,
    load: F,
) -> CollectionResource<T, E>
where
    D: Clone + PartialEq + 'static,
    T: 'static,
    E: 'static,
    F: FnOnce(D) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    let result = use_state(|| None::<(D, Result<Rc<T>, Rc<E>>)>);
    {
        let result = result.clone();
        use_effect_with(dependency.clone(), move |dependency| {
            let active = Rc::new(Cell::new(true));
            let task_active = active.clone();
            let dependency = dependency.clone();
            let future = load(dependency.clone());
            result.set(None);
            spawn_local(async move {
                let loaded = future.await.map(Rc::new).map_err(Rc::new);
                if task_active.get() {
                    result.set(Some((dependency, loaded)));
                }
            });
            move || active.set(false)
        });
    }
    match result.as_ref() {
        Some((completed, Ok(value))) if completed == &dependency => {
            CollectionResource::Ready(value.clone())
        }
        Some((completed, Err(error))) if completed == &dependency => {
            CollectionResource::Failed(error.clone())
        }
        _ => CollectionResource::Loading,
    }
}
