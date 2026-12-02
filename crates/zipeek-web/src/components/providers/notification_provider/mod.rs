mod card;
mod speech_events;
mod state;

use yew::prelude::*;

pub(crate) use state::{ExportOperation, Notification, NotificationKind};
use state::{Action, NotificationState, VISIBLE_LIMIT};

#[derive(Clone, PartialEq)]
pub(crate) struct NotificationService(pub Callback<Notification>);

impl NotificationService {
    pub fn publish(&self, notification: Notification) {
        self.0.emit(notification);
    }

    pub fn success(&self, text: impl Into<String>) {
        self.publish(Notification::new(NotificationKind::Success, text, None));
    }

    pub fn error(&self, text: impl Into<String>) {
        self.publish(Notification::new(NotificationKind::Error, text, None));
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct NotificationProviderProps {
    pub children: Children,
}

#[function_component(NotificationProvider)]
pub(crate) fn notification_provider(props: &NotificationProviderProps) -> Html {
    let state = use_reducer_eq(NotificationState::default);
    let publish = use_callback(state.dispatcher(), |notification: Notification, dispatcher| {
        dispatcher.dispatch(Action::Publish(notification));
    });
    speech_events::use_speech_events(publish.clone());
    let dispatch = use_callback(state.dispatcher(), |action: Action, dispatcher| dispatcher.dispatch(action));
    html! {
        <ContextProvider<NotificationService> context={NotificationService(publish)}>
            {props.children.clone()}
            <aside aria-label="Notifications" class="pointer-events-none fixed top-16 right-4 z-[120] flex max-h-[60vh] lg:top-auto lg:bottom-4 lg:max-h-[75vh] w-[min(24rem,calc(100vw-2rem))] flex-col overflow-y-auto">
                {for state.entries.iter().take(VISIBLE_LIMIT).map(|entry| html! {
                    <card::NotificationCard key={entry.id.key()} entry={entry.clone()} on_action={dispatch.clone()} />
                })}
            </aside>
        </ContextProvider<NotificationService>>
    }
}
