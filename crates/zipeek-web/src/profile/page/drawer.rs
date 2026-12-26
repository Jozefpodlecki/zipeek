use crate::app::ordered_drawer_items;
use crate::settings::use_preferences_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_ui::button::Button;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

#[derive(Clone, Copy)]
enum Movement {
    Up,
    Down,
}

#[function_component(DrawerPreferences)]
pub fn drawer_preferences() -> Html {
    let notifications = use_notification_bus();
    let preferences = use_preferences_service();
    let settings = {
        let preferences = preferences.clone();
        crate::settings::use_preference_value(|preferences| preferences.clone())
    };
    let error = use_state(|| None::<String>);
    let items = ordered_drawer_items(&settings.drawer_order);
    let count = items.len();
    let reset = {
        let preferences = preferences.clone();
        let settings = settings.clone();
        let notifications = notifications.navigation.clone();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            let error = error.clone();
            let notifications = notifications.clone();
            let preferences = preferences.clone();
            let settings = settings.clone();
            spawn_local(async move {
                match preferences.update(|value| value.drawer_order.clear()).await {
                    Ok(()) => {
                        settings.set(preferences.read());
                        error.set(None);
                        notifications.publish();
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    html! {
            <section
                data-component="profile-drawer-settings"
                class="mx-auto max-w-3xl rounded-2xl border border-line bg-surface p-4 sm:p-5"
            >
                <div class="mb-3 flex items-center justify-between gap-3"><h2 class={Typography::Heading.class()}>{"Navigation order"}</h2><Button on_click={reset} title="Reset order" label="Reset order" class="grid size-9 place-items-center rounded-lg text-muted hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" /></Button></div>
                {if let Some(message) = &*error { html! { <p role="alert" class="mb-3 text-sm text-danger">{message}</p> } } else { Html::default() }}
                <ol class="divide-y divide-line">
                    {for items.into_iter().enumerate().map(|(index, item)| {
                        let required = item.required();
                        let checked = item.visible(&settings);
                        let onchange = {
                            let preferences = preferences.clone();
                            let notifications = notifications.navigation.clone();
                            let settings = settings.clone();
                            let error = error.clone();
                            let destination = item.destination.clone();
                            Callback::from(move |visible: bool| {
    let destination = destination.clone();
    let error = error.clone();
    let notifications = notifications.clone();
    let preferences = preferences.clone();
    let settings = settings.clone();
    spawn_local(async move {

                                if required { return; }
                                match preferences.update(|value| {
                                    value.set_drawer_visibility(&destination, visible);
                                }).await {
                                    Ok(()) => { settings.set(preferences.read()); error.set(None); notifications.publish(); }
                                    Err(message) => error.set(Some(message)),
                                }

    });
    })
                        };
                        let move_button = |movement: Movement| {
                            let preferences = preferences.clone();
                            let notifications = notifications.navigation.clone();
                            let settings = settings.clone();
                            let error = error.clone();
                            let destination = item.destination.clone();
                            let disabled = match movement { Movement::Up => index == 0, Movement::Down => index + 1 == count };
                            let label = format!("Move {} {}", item.label, match movement { Movement::Up => "up", Movement::Down => "down" });
                            let onclick = Callback::from(move |_: MouseEvent| {
    let destination = destination.clone();
    let error = error.clone();
    let notifications = notifications.clone();
    let preferences = preferences.clone();
    let settings = settings.clone();
    spawn_local(async move {

                                match preferences.update(|value| {
                                    let order: Vec<_> = ordered_drawer_items(&value.drawer_order).into_iter().map(|item| item.destination).collect();
                                    if let Some(position) = order.iter().position(|entry| entry == &destination) {
                                        let other = match movement { Movement::Up => position.checked_sub(1), Movement::Down => position.checked_add(1).filter(|next| *next < order.len()) };
                                        if let Some(other) = other { value.swap_drawer_destinations(&order, &destination, &order[other]); }
                                    }
                                }).await {
                                    Ok(()) => { settings.set(preferences.read()); error.set(None); notifications.publish(); }
                                    Err(message) => error.set(Some(message)),
                                }

    });
    });
                            html! {
                                <Button
                                    on_click={onclick}
                                    disabled={disabled}
                                    title={label.clone()}
                                    label={label}
                                    class="grid size-9 place-items-center rounded-md text-muted hover:bg-raised hover:text-ink disabled:opacity-25 focus-visible:outline-2 focus-visible:outline-accent"
                                >
                                    <Icon
                                        data={match movement { Movement::Up => IconData::LUCIDE_ARROW_UP, Movement::Down => IconData::LUCIDE_ARROW_DOWN }}
                                        width="17px"
                                    />
                                </Button>
                            }
                        };
                        html! {
                            <li
                                key={item.destination.as_str().to_owned()}
                                class="flex items-center gap-2 py-1.5 text-sm"
                            >
                                <span class="w-6 text-center text-xs tabular-nums text-muted">{index + 1}</span>
                                <label class="flex min-w-0 flex-1 cursor-theme-pointer items-center gap-3 py-2"><Icon data={item.icon} width="18px" height="18px" /><span class="flex-1">{item.label}</span><Checkbox state={CheckState::from(checked)} disabled={required} on_change={onchange} label={format!("Show {} in drawer", item.label)} /></label>
                                {move_button(Movement::Up)}{move_button(Movement::Down)}
                            </li>
                        }
                    })}
                </ol>
            </section>
        }
}
