use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::practice_draft::PracticeDraft;
use zipeek_ui::feedback::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub draft: PracticeDraft,
    pub can_start: bool,
    pub launching: bool,
    pub pending_label: Option<&'static str>,
    pub gate_described: bool,
    pub on_start: Callback<MouseEvent>,
}

#[function_component(PracticeStartButton)]
pub fn practice_start_button(props: &Props) -> Html {
    let supported = props.draft.supports_local_vocabulary_session();
    let on_start = props.on_start.clone();
    let label = if props.launching { "Preparing practice" } else { props.pending_label.unwrap_or("Start practice") };
    html! {
        <button
            type="button"
            data-practice-start=""
            data-practice-local-start={if supported { "" } else { "inactive" }}
            data-spot-mistake-local-start={if props.draft.has_exercise("spot-mistake") && supported { "" } else { "inactive" }}
            data-practice-planned-start={if props.draft.length.resumable_rounds().is_some() && supported { "" } else { "inactive" }}
            data-translation-setup-start={if props.draft.translation_session_only() { "" } else { "inactive" }}
            aria-label={label}
            title={label}
            aria-describedby={props.gate_described.then_some("practice-start-gate")}
            aria-busy={(props.launching || props.pending_label.is_some()).to_string()}
            disabled={!props.can_start}
            onclick={on_start}
            class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-brand-action text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:cursor-theme-disabled disabled:opacity-60"
        >
            if props.launching || props.pending_label.is_some() {
                <Spinner size={SpinnerSize::Compact} />
            } else {
                <span aria-hidden="true"><Icon data={IconData::LUCIDE_PLAY} width="20px" height="20px" /></span>
            }
        </button>
    }
}
