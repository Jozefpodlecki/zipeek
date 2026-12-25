mod card;
mod receipt;
mod speech_events;
mod state;
mod timer;

use yew::prelude::*;

use state::NotificationReducer;
use zipeek_plugin_web::contexts::notifications::NotificationService;
use zipeek_application::notifications::*;

#[derive(Properties, PartialEq)]
pub struct NotificationProviderProps {
    pub children: Children,
}

#[function_component(NotificationProvider)]
pub fn notification_provider(props: &NotificationProviderProps) -> Html {
    let state = use_reducer_eq(NotificationReducer::default);
    let publish = use_callback(
        state.dispatcher(),
        |notification: Notification, dispatcher| {
            dispatcher.dispatch(Action::Publish(notification));
        },
    );
    speech_events::use_speech_events(publish.clone());
    let dispatch = use_callback(state.dispatcher(), |action: Action, dispatcher| {
        dispatcher.dispatch(action)
    });
    html! {
        <ContextProvider<NotificationService> context={NotificationService::new(publish)}>
            {props.children.clone()}
            <aside
                aria-label="Notifications"
                class="pointer-events-none fixed top-16 right-4 z-[120] flex max-h-[60vh] lg:top-auto lg:bottom-4 lg:max-h-[75vh] w-[min(24rem,calc(100vw-2rem))] flex-col overflow-y-auto"
            >
                {for (*state).0.entries.iter().take(VISIBLE_LIMIT).map(|entry| html! {
                    <card::NotificationCard
                        key={entry.id.key()}
                        entry={entry.clone()}
                        on_action={dispatch.clone()}
                    />
                })}
            </aside>
        </ContextProvider<NotificationService>>
    }
}
