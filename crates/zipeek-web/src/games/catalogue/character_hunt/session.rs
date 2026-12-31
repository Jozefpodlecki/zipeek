use chrono::Utc;
use gloo::timers::callback::Timeout;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use zipeek_exercises::character_hunt::*;

use super::{
    board::HuntBoard, context::HuntSessionContext, controls::HuntControls, progress::HuntProgress,
    state::HuntState,
};

#[derive(Properties, PartialEq)]
pub struct HuntSessionProps {
    pub candidates: Vec<Candidate>,
    pub difficulty: Difficulty,
    pub rounds: Option<u16>,
    #[prop_or_default]
    pub instance_seed: Option<u64>,
    #[prop_or_default]
    pub on_completed: Option<Callback<()>>,
}

#[function_component(HuntSession)]
pub fn hunt_session(props: &HuntSessionProps) -> Html {
    let sequence = use_mut_ref(|| 0_u64);
    let identity = use_memo(
        (
            props.candidates.clone(),
            props.difficulty,
            props.rounds,
            props.instance_seed,
        ),
        move |_| {
            let mut revision = sequence.borrow_mut();
            *revision = revision.wrapping_add(1);
            *revision
        },
    );
    html! {
        <HuntSessionInstance
            key={(*identity).to_string()}
            candidates={props.candidates.clone()}
            difficulty={props.difficulty}
            rounds={props.rounds}
            instance_seed={props.instance_seed}
            on_completed={props.on_completed.clone()}
        />
    }
}

#[function_component(HuntSessionInstance)]
fn hunt_session_instance(props: &HuntSessionProps) -> Html {
    let candidates = props.candidates.clone();
    let difficulty = props.difficulty;
    let rounds = props.rounds;
    let seed = props
        .instance_seed
        .unwrap_or_else(|| Utc::now().timestamp_millis() as u64);
    let session = use_reducer(move || HuntState::new(candidates, difficulty, rounds, seed));

    {
        let session = session.clone();
        use_effect_with(
            session
                .hint
                .as_ref()
                .filter(|hint| !hint.manual)
                .map(|hint| hint.revision),
            move |revision| {
                let timeout = (*revision).map(|revision| {
                    Timeout::new(950, move || {
                        session.dispatch(HuntAction::ClearHint(revision))
                    })
                });
                move || drop(timeout)
            },
        );
    }
    {
        let session = session.clone();
        use_effect_with(
            session.incorrect.as_ref().map(|feedback| feedback.revision),
            move |revision| {
                let timeout = (*revision).map(|revision| {
                    Timeout::new(450, move || {
                        session.dispatch(HuntAction::ClearIncorrect(revision))
                    })
                });
                move || drop(timeout)
            },
        );
    }

    let hunt_board_content = {
        if session.board().is_some() {
            html! {
                <div
                    class="grid min-h-0 items-start gap-3 sm:grid-cols-[minmax(0,1fr)_minmax(0,0.72fr)]"
                >
                    <div
                        class="flex min-h-0 items-start justify-center"
                    >
                        <HuntBoard />
                    </div>
                    <HuntProgress />
                </div>
            }
        } else {
            html! {<p
                role="alert"
                class="rounded-xl border border-line bg-surface p-5"
            >
                {match &session.phase {
                    HuntPhase::Failed(error) => {
                        let size = session.difficulty.size();
                        format!("Cannot build a solvable {size} × {size} board from this vocabulary: {error:?}. Choose an easier difficulty or a larger vocabulary source.")
                    }
                    _ => String::new(),
                }}
            </p>}
        }
    };
    html! {
        <ContextProvider<HuntSessionContext> context={HuntSessionContext::new(session.clone(), props.on_completed.clone())}>
            <div
                data-hunt-session=""
                class="flex min-h-0 flex-col gap-3"
            >
                {if props.rounds != Some(1) {
                    html! { <div data-hunt-session-info="" class="text-right text-xs text-muted tabular-nums" aria-label="Round">
                        {format!("{} / {}", session.round, session.total_rounds.map(|count| count.to_string()).unwrap_or_else(|| "∞".to_owned()))}
                    </div> }
                } else { Html::default() }}
                {hunt_board_content}
                {if let Some(error) = &session.next_error { html! {
                    <p
                        role="alert"
                        class={Typography::BodyMuted.class()}
                    >
                        {format!("Could not prepare the next board ({error:?}). Try Next round again.")}
                    </p>
                } } else { Html::default() }}
                {if session.board().is_some() {
                    html! {<HuntControls />}
                } else { Html::default() }}
            </div>
        </ContextProvider<HuntSessionContext>>
    }
}
