use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::super::contracts::AudioCommand;
use super::super::round::{Outcome, Selection, Tile};
use super::super::state::Session;
use super::board::Board;
use super::inspector::Inspector;

#[derive(Properties, PartialEq)]
pub struct SessionWorkspaceProps {
    pub session: Session,
    pub disabled: bool,
    pub on_choose: Callback<Tile>,
    pub on_audio: Callback<AudioCommand>,
    pub on_next: Callback<MouseEvent>,
    pub on_review: Callback<MouseEvent>,
    pub on_finish: Callback<MouseEvent>,
    pub on_settings: Callback<MouseEvent>,
    pub on_exit: Callback<MouseEvent>,
}

const ACTION_CLASS: &str = "grid size-10 shrink-0 place-items-center rounded-lg border border-line bg-surface text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";

#[function_component(SessionWorkspace)]
pub fn session_workspace(props: &SessionWorkspaceProps) -> Html {
    let session = &props.session;
    let controls = [
        (
            "Game settings",
            IconData::LUCIDE_SETTINGS,
            props.on_settings.clone(),
        ),
        (
            "Finish game",
            IconData::LUCIDE_SQUARE,
            props.on_finish.clone(),
        ),
        ("Exit game", IconData::LUCIDE_LOG_OUT, props.on_exit.clone()),
    ];
    let status = match session.round.selection() {
        Selection::Incorrect { .. } => "Not a match",
        _ if session.round.complete() => "Round complete",
        _ => "",
    };
    let score = format!(
        "{} matched · {} attempts",
        session.round.matched_count(),
        session.round.attempts()
    );
    let outcomes = session.round.outcomes();
    let previous_history = session.previous_history();
    let key = format!("{:?}", session.board_identity());
    let next_label = if session.last_round() {
        "Show results"
    } else {
        "Next round"
    };
    html! {
        <section class="flex h-full min-h-0 w-full flex-col" aria-label="Icon Pairs board" data-icon-pairs-workspace="" data-icon-pairs-review-round={session.is_review().to_string()}>
            <header class="flex shrink-0 justify-end gap-2 px-3 py-2 sm:p-4">
                {for controls.into_iter().map(|(label, icon, onclick)| html! {
                    <button type="button" key={label} class={ACTION_CLASS} aria-label={label} title={label} disabled={props.disabled} {onclick}>
                        <Icon data={icon} width="20px" height="20px" />
                    </button>
                })}
            </header>
            <div class="sr-only" aria-label="Game progress" data-icon-pairs-round={session.round_number().to_string()}>
                {format!("Round {} · {} pairs", session.round_number(), session.round.words().len())}
                <span data-icon-pairs-score="" data-icon-pairs-attempts={session.round.attempts().to_string()} data-icon-pairs-matched-count={session.round.matched_count().to_string()}>{score}</span>
            </div>
            <span class="sr-only" role="status" aria-live="polite" data-icon-pairs-feedback="">{status}</span>
            <div class="flex min-h-0 flex-1 flex-col overflow-y-auto px-3 pb-3 sm:px-5">
                <div class="mx-auto my-auto flex w-full max-w-6xl flex-col gap-3">
                    <div class="flex gap-1" role="group" aria-label="Round outcomes" data-icon-pairs-progress="">
                        {for (0..session.round.words().len()).map(|slot| {
                            let (label, color, mark) = match outcomes.get(slot).copied() {
                                Some(Outcome::Failed) => ("Failed", "bg-raised text-danger border-danger", "×"),
                                Some(Outcome::Assisted) => ("Assisted", "bg-accent-soft text-ink", "~"),
                                Some(Outcome::Matched) => ("Matched", "bg-brand-action text-white", "✓"),
                                None => ("Pending", "bg-raised text-muted", ""),
                            };
                            html! { <span class={format!("flex h-4 min-w-0 flex-1 items-center justify-center rounded-sm border border-line text-xs {color}")} title={label} aria-label={format!("Pair {}: {label}", slot + 1)} data-outcome={label}>{mark}</span> }
                        })}
                    </div>
                    <div class="grid min-w-0 grid-cols-1 items-stretch gap-3 lg:grid-cols-[minmax(0,1fr)_minmax(15rem,25%)]">
                        <Board {key} round={session.round.clone()} config={session.config} disabled={props.disabled} on_choose={props.on_choose.clone()} />
                        <Inspector candidate={session.round.inspected().cloned()} {previous_history} round={session.round.clone()} on_audio={props.on_audio.clone()} disabled={props.disabled} />
                    </div>
                    <div class="flex h-11 shrink-0 justify-end gap-2">
                        if session.can_review() {
                            <button type="button" data-icon-pairs-review="" class={ACTION_CLASS} aria-label="Review difficult pairs" title="Review difficult pairs" disabled={props.disabled} onclick={props.on_review.clone()}>
                                <Icon data={IconData::LUCIDE_ROTATE_CCW} width="22px" height="22px" />
                            </button>
                        }
                        if session.round.complete() {
                            <button type="button" data-icon-pairs-next="" class="grid size-11 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent" aria-label={next_label} title={next_label} disabled={props.disabled} onclick={props.on_next.clone()}>
                                <Icon data={IconData::LUCIDE_ARROW_RIGHT} width="22px" height="22px" />
                            </button>
                        }
                    </div>
                </div>
            </div>
        </section>
    }
}
