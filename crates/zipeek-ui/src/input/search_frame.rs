use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct SearchFrameProps {
    pub class: Classes,
    pub children: Children,
    #[prop_or_default]
    pub show_icon: bool,
}

#[function_component(SearchFrame)]
pub fn search_frame(props: &SearchFrameProps) -> Html {
    html! {
        <div class={classes!("search-frame", props.class.clone())}>
            if props.show_icon {
                <Icon
                    data={IconData::LUCIDE_SEARCH}
                    width="17px"
                    height="17px"
                />
            }
            {for props.children.iter()}
        </div>
    }
}
