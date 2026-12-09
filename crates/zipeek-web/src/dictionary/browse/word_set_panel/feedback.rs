use zipeek_ui::typography::Typography;
use zipeek_ui::button::Button;
use crate::word_sets::WordSetsFeedback;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct WordSetMessagesProps {
    pub load_error: Option<String>,
    pub feedback: Option<WordSetsFeedback>,
    pub on_reload: Callback<MouseEvent>,
}

#[function_component(WordSetMessages)]
pub fn word_set_messages(props: &WordSetMessagesProps) -> Html {
    html! {
        <>
            {props.load_error.as_ref().map(|error| html! {
                <div role="alert" class="text-sm text-danger">
                    <p>{format!("Word Sets unavailable: {error}")}</p>
                    <Button class="min-h-10 underline" on_click={props.on_reload.clone()}>
                        {"Retry loading"}
                    </Button>
                </div>
            }).unwrap_or_default()}
            {match props.feedback.as_ref() {
                Some(WordSetsFeedback::Error(message)) => html! {
                    <p role="alert" class="text-sm text-danger">{message}</p>
                },
                Some(WordSetsFeedback::Success(message)) => html! {
                    <p role="status" class={Typography::BodyMuted.class()}>{message}</p>
                },
                None => Html::default(),
            }}
        </>
    }
}
