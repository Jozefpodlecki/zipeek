use yew::prelude::*;
use zipeek_application::operations::RequestScope;

#[hook]
pub fn use_request_scope() -> RequestScope {
    let storage = use_mut_ref(RequestScope::default);
    let scope = storage.borrow().clone();
    {
        let scope = scope.clone();
        use_effect_with((), move |_| move || scope.close());
    }
    scope
}
