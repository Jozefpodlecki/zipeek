use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::appearance::manager::AppearanceManager;
use crate::appearance::manager::AppearanceProvider;
use crate::appearance::motion::ThemeTransitionTimer;
use crate::appearance::theme::ThemeManager;
use zipeek_plugin_web::contexts::appearance::Theme;
use zipeek_plugin_web::contexts::appearance::ThemeCommands;

#[derive(Properties, PartialEq)]
pub struct ThemeProviderProps {
    pub manager: ThemeManager,
    pub appearance_manager: AppearanceManager,
    pub children: Children,
}

#[function_component(ThemeProvider)]
pub fn theme_provider(props: &ThemeProviderProps) -> Html {
    let manager = props.manager.clone();
    let theme = use_state_eq(move || manager.load());
    let theme_root = props.manager.browser_document().root().clone();
    let transition_timer = use_mut_ref(move || ThemeTransitionTimer::new(theme_root));
    let toggle = {
        let theme = theme.clone();
        let manager = props.manager.clone();
        let transition_timer = transition_timer.clone();
        Callback::from(move |()| {
            let theme = theme.clone();
            let manager = manager.clone();
            let transition_timer = transition_timer.clone();
            spawn_local(async move {
                let next = manager.load().toggled();
                match manager.save(next).await {
                    Ok(()) => {
                        transition_timer.borrow_mut().begin();
                        theme.set(manager.load());
                    }
                    Err(error) => log::error!("Could not save theme preference: {error}"),
                }
            });
        })
    };
    {
        let manager = props.manager.clone();
        use_effect_with((*theme, manager), move |(current, manager)| {
            if let Err(error) = manager.apply(*current) {
                log::warn!("Could not apply document theme: {error}");
            }
        });
    }
    {
        let theme = theme.clone();
        let manager = props.manager.clone();
        use_effect_with(manager.clone(), move |_| {
            let store = manager.preferences().store().clone();
            let subscription = store.subscribe(move || theme.set(manager.load()));
            move || drop(subscription)
        });
    }
    html! {
        <AppearanceProvider
            manager={props.appearance_manager.clone()}
            preferences={props.manager.preferences().clone()}
        >
        <ContextProvider<ThemeCommands> context={ThemeCommands::new(toggle)}>
            <ContextProvider<Theme> context={*theme}>
                {props.children.clone()}
            </ContextProvider<Theme>>
        </ContextProvider<ThemeCommands>>
        </AppearanceProvider>
    }
}
