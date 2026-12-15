use zipeek_plugin_web::contexts::appearance::Theme;
use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, PartialEq)]
pub struct ThemeState {
    pub current: Theme,
    pub modified: bool,
}

pub enum ThemeAction {
    Toggle,
    Set(Theme),
}

impl ThemeState {
    pub fn new(current: Theme) -> Self {
        Self {
            current,
            modified: false,
        }
    }
}

impl Reducible for ThemeState {
    type Action = ThemeAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            ThemeAction::Toggle => Self {
                current: self.current.toggled(),
                modified: true,
            }
            .into(),
            ThemeAction::Set(current) => Self {
                current,
                modified: true,
            }
            .into(),
        }
    }
}
