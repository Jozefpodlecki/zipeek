use gloo::timers::callback::Timeout;
use std::rc::Rc;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub(crate) enum ToastKind {
    Success,
    Error,
}

#[derive(Clone, PartialEq)]
pub(crate) struct ToastMessage {
    pub text: String,
    pub kind: ToastKind,
}

#[derive(Clone, PartialEq)]
pub(crate) struct ToastBus(pub Callback<ToastMessage>);

impl ToastBus {
    pub fn success(&self, text: impl Into<String>) {
        self.0.emit(ToastMessage {
            text: text.into(),
            kind: ToastKind::Success,
        });
    }
    pub fn error(&self, text: impl Into<String>) {
        self.0.emit(ToastMessage {
            text: text.into(),
            kind: ToastKind::Error,
        });
    }
}

#[derive(Clone, PartialEq, Default)]
struct ToastState {
    sequence: u64,
    current: Option<(u64, ToastMessage)>,
}

enum ToastAction {
    Publish(ToastMessage),
    Dismiss,
    Expire(u64),
}

impl Reducible for ToastState {
    type Action = ToastAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ToastAction::Publish(message) => {
                next.sequence = next.sequence.wrapping_add(1);
                next.current = Some((next.sequence, message));
            }
            ToastAction::Dismiss => next.current = None,
            ToastAction::Expire(id) => {
                if next
                    .current
                    .as_ref()
                    .is_some_and(|(current, _)| *current == id)
                {
                    next.current = None;
                }
            }
        }
        Rc::new(next)
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct ToastProviderProps {
    pub children: Children,
}

#[function_component(ToastProvider)]
pub(crate) fn toast_provider(props: &ToastProviderProps) -> Html {
    let toast = use_reducer_eq(ToastState::default);
    let publish = {
        let toast = toast.clone();
        Callback::from(move |message: ToastMessage| toast.dispatch(ToastAction::Publish(message)))
    };
    {
        let publish = publish.clone();
        use_effect_with((), move |_| {
            let listeners = web_sys::window().map(|window| {
                let fallback = publish.clone();
                let unavailable = publish.clone();
                (
                    gloo::events::EventListener::new(&window, "zipeek:speech-browser-fallback", move |_| {
                        fallback.emit(ToastMessage { text: "Local pronunciation unavailable. Trying browser speech instead.".to_owned(), kind: ToastKind::Success });
                    }),
                    gloo::events::EventListener::new(&window, "zipeek:speech-unavailable", move |_| {
                        unavailable.emit(ToastMessage { text: "Mandarin audio could not play. Check your browser speech voices or audio settings.".to_owned(), kind: ToastKind::Error });
                    }),
                )
            });
            move || drop(listeners)
        });
    }
    {
        let toast = toast.clone();
        let current_id = toast.current.as_ref().map(|(id, _)| *id);
        use_effect_with(current_id, move |id| {
            let timer = id.map(|id| {
                let toast = toast.clone();
                Timeout::new(3800, move || toast.dispatch(ToastAction::Expire(id)))
            });
            move || drop(timer)
        });
    }
    let dismiss = {
        let toast = toast.clone();
        Callback::from(move |_| toast.dispatch(ToastAction::Dismiss))
    };
    let toast_content = {
        if let Some((_, message)) = toast.current.as_ref() {
            let element_classes_1 = classes!(
                "fixed",
                "bottom-5",
                "left-5",
                "z-[120]",
                "flex",
                "max-w-sm",
                "items-center",
                "gap-3",
                "rounded-xl",
                "border",
                "bg-surface",
                "px-4",
                "py-3",
                "text-sm",
                "shadow-xl",
                if message.kind == ToastKind::Error {
                    "border-red-500/60"
                } else {
                    "border-emerald-500/60"
                },
            );
            html! {
                <div
                    data-component="app-toast"
                    role={if message.kind == ToastKind::Error {"alert"} else {"status"}}
                    class={element_classes_1}
                >
                    <span
                        aria-hidden="true"
                        class="font-bold text-accent"
                    >
                        {if message.kind == ToastKind::Error {"!"} else {"✓"}}
                    </span>
                    <span
                        class="flex-1"
                    >
                        {&message.text}
                    </span>
                    <button
                        type="button"
                        aria-label="Dismiss notification"
                        onclick={dismiss}
                        class="rounded px-2 py-1 text-muted hover:bg-raised"
                    >
                        {"×"}
                    </button>
                </div>
            }
        } else {
            Html::default()
        }
    };
    html! {
        <ContextProvider<ToastBus> context={ToastBus(publish)}>
            {props.children.clone()}
            {toast_content}
        </ContextProvider<ToastBus>>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_expiry_does_not_dismiss_newer_toast() {
        let state = Rc::new(ToastState::default()).reduce(ToastAction::Publish(ToastMessage {
            text: "first".into(),
            kind: ToastKind::Success,
        }));
        let state = state.reduce(ToastAction::Publish(ToastMessage {
            text: "second".into(),
            kind: ToastKind::Error,
        }));
        let state = state.reduce(ToastAction::Expire(1));
        assert_eq!(
            state
                .current
                .as_ref()
                .map(|(_, message)| message.text.as_str()),
            Some("second")
        );
        let state = state.reduce(ToastAction::Expire(2));
        assert!(state.current.is_none());
    }
}
