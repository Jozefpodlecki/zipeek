use super::MATERIAL_ACTION_CLASSES;
use crate::app::*;
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_core::material::*;
use zipeek_db::word_sets::*;
use zipeek_ui::button::IconButton;

#[derive(Properties, PartialEq)]
pub struct MaterialPracticeActionProps {
    pub set: MaterialSet,
}

#[function_component(MaterialPracticeAction)]
pub fn material_practice_action(props: &MaterialPracticeActionProps) -> Html {
    let navigator = use_required_navigator();
    let notifications = use_notification_service();
    if props.set.kind != AcquisitionKind::Vocabulary {
        return Html::default();
    }
    let count = props.set.member_count as usize;
    let (available, label) = if count < MIN_PRACTICE_WORDS {
        (false, "Not enough words for Practice")
    } else if count > MAX_WORDS {
        (
            false,
            "Collection exceeds the current Practice snapshot limit",
        )
    } else {
        (true, "Practice acquired vocabulary")
    };
    let source = format!("acquired:{}", props.set.id);
    let onclick = Callback::from(move |_: MouseEvent| {
        if let Err(error) =
            navigator.push_with_query(&Route::PracticeSetup, &[("source", source.as_str())])
        {
            log::error!("Could not open acquired material: {error}");
            notifications.error("Could not open Practice");
        }
    });
    html! {
        <IconButton
            title={label}
            label={label}
            disabled={!available}
            on_click={onclick}
            class={MATERIAL_ACTION_CLASSES}
            icon={IconData::LUCIDE_PLAY}
            width="18px"
            height="18px"
        />
    }
}
