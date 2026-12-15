use yew::prelude::*;

use crate::appearance::manager::AppearanceManager;
use crate::appearance::manager::AppearanceProvider;
use crate::appearance::motion::ThemeTransitionTimer;
use crate::appearance::state::ThemeAction;
use crate::appearance::state::ThemeState;
use zipeek_plugin_web::contexts::appearance::Theme;
use zipeek_plugin_web::contexts::appearance::ThemeCommands;
use crate::appearance::theme::ThemeManager;

#[derive(Properties, PartialEq)]
pub struct ThemeProviderProps {
    pub manager: ThemeManager,
    pub appearance_manager: AppearanceManager,
    pub children: Children,
}

#[function_component(ThemeProvider)]
pub fn theme_provider(props: &ThemeProviderProps) -> Html {
    let manager = props.manager.clone();
    let theme = use_reducer_eq(move || ThemeState::new(manager.load()));
    let theme_root = props.manager.browser_document().root().clone();
    let transition_timer = use_mut_ref(move || ThemeTransitionTimer::new(theme_root));
    let toggle = {
        let dispatcher = theme.dispatcher();
        let transition_timer = transition_timer.clone();
        Callback::from(move |()| {
            transition_timer.borrow_mut().begin();
            dispatcher.dispatch(ThemeAction::Toggle);
        })
    };
    {
        let manager = props.manager.clone();
        use_effect_with(
            (theme.current, theme.modified, manager),
            move |(current, modified, manager)| {
                if let Err(error) = manager.apply(*current) {
                    log::warn!("Could not apply document theme: {error}");
                }
                if *modified {
                    if let Err(error) = manager.save(*current) {
                        log::warn!("Could not save theme preference: {error}");
                    }
                }
            },
        );
    }
    html! {
        <AppearanceProvider
            manager={props.appearance_manager.clone()}
            preferences={props.manager.preferences().clone()}
        >
        <ContextProvider<ThemeCommands> context={ThemeCommands::new(toggle)}>
            <ContextProvider<Theme> context={theme.current}>
                {props.children.clone()}
            </ContextProvider<Theme>>
        </ContextProvider<ThemeCommands>>
        </AppearanceProvider>
    }
}
