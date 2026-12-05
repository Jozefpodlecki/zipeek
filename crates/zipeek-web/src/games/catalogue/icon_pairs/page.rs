use yew::prelude::*;
use zipeek_games::icon_pairs::{IconPairs, LeavePrompt, RecordingSnapshot};
use zipeek_pedagogy::learning::recorded_games::RecordedGameDetails;

use crate::app::{Route, use_required_navigator};
use crate::games::recording::use_game_recording;
use crate::shared::ui::{ConfirmationActionPresentation, ConfirmationDialog};

use super::audio::use_icon_audio;
use super::dictionary::use_icon_dictionary;

#[derive(Properties, PartialEq)]
struct IconPairsRecordingProps {
    snapshot: RecordingSnapshot,
}

#[function_component(IconPairsRecording)]
fn icon_pairs_recording(props: &IconPairsRecordingProps) -> Html {
    let details = props
        .snapshot
        .result
        .as_ref()
        .map(|result| RecordedGameDetails::IconPairs {
            words: result.words.clone(),
            matched_pairs: result.matched_pairs,
            pair_attempts: result.pair_attempts,
        });
    use_game_recording(props.snapshot.active, details)
}

#[function_component(IconPairsPage)]
pub fn icon_pairs_page() -> Html {
    let navigator = use_required_navigator();
    let (catalogue, on_retry) = use_icon_dictionary();
    let on_audio = use_icon_audio();
    let on_exit = Callback::from(move |()| navigator.push(&Route::Games));
    let render_recording = Callback::from(|snapshot: RecordingSnapshot| {
        let key = snapshot
            .round_key
            .clone()
            .unwrap_or_else(|| "setup".to_owned());
        html! { <IconPairsRecording {key} {snapshot} /> }
    });
    let render_confirmation = Callback::from(|prompt: LeavePrompt| {
        html! {
            <ConfirmationDialog title="Leave game?" description="The unfinished round will be discarded. Completed rounds retain their existing history policy."
                confirm_label="Leave game" action_presentation={ConfirmationActionPresentation::Icons}
                on_cancel={prompt.on_cancel} on_confirm={prompt.on_confirm} />
        }
    });
    html! {
        <IconPairs {catalogue} {on_retry} {on_exit} {on_audio} {render_recording} {render_confirmation} />
    }
}
