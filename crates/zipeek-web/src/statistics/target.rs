use crate::dictionary::use_word_query_service;
use crate::platform::service_hooks::use_database_service;
use crate::settings::use_preferences_service;
use crate::shared::notifications::Revision;
use crate::simulator::*;
use std::{cell::Cell, iter::once, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::*;
use zipeek_db::learning::queries::LearningQuery;
use zipeek_pedagogy::learning::LearningItem;
use zipeek_plugin_web::contexts::notifications::*;
use zipeek_services::learning::LearningHistoryRepository;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

pub use zipeek_application::statistics::TargetProgress;
pub type TargetState = zipeek_application::statistics::TargetState<String>;

#[derive(Clone, PartialEq)]
pub struct LearningTargetContext {
    pub target: Option<HskLevel>,
    pub state: TargetState,
    pub select: Callback<Option<HskLevel>>,
}

#[derive(Properties, PartialEq)]
pub struct LearningTargetProviderProps {
    pub children: Children,
}

#[function_component(LearningTargetProvider)]
pub fn learning_target_provider(props: &LearningTargetProviderProps) -> Html {
    let preferences = use_preferences_service();
    let bus = use_notification_bus();
    let notifications = use_notification_service();
    let words = use_word_query_service();
    let database = use_database_service();
    let simulator = use_context::<SimulatorTaskContext>();
    let paused = simulator.as_ref().is_some_and(|context| {
        matches!(
            context.state.phase,
            TaskPhase::Running | TaskPhase::Stopping
        )
    });
    let revision = use_reducer_eq(Revision::default);
    {
        let revision = revision.dispatcher();
        let bus = bus.clone();
        use_effect_with((), move |_| {
            let subscriptions = [bus.learning, bus.recording, bus.configuration].map(|event| {
                let revision = revision.clone();
                event.subscribe(move || revision.dispatch(()))
            });
            move || drop(subscriptions)
        });
    }
    let config = preferences.read();
    let target = config.learning_target.and_then(|(system, level)| {
        HskSystem::from_number(system)
            .and_then(|system| HskLevel::try_from((system, i32::from(level))).ok())
    });
    let snapshot = use_state(|| None::<(HskLevel, u64, Result<TargetProgress, String>)>);
    {
        let snapshot = snapshot.clone();
        use_effect_with(
            (target, paused, revision.0),
            move |(target, paused, revision)| {
                let active = Rc::new(Cell::new(true));
                if let Some(target) = *target
                    && !*paused
                {
                    let pending = active.clone();
                    let revision = *revision;
                    spawn_local(async move {
                        let result = async {
                            let ids = words
                                .hsk_member_ids(target)
                                .await
                                .map_err(|error| error.to_string())?;
                            let repository = LearningHistoryRepository::new(database);
                            let mut progress = TargetProgress {
                                total: 0,
                                recognized: 0,
                            };
                            for batch in ids.chunks(512) {
                                if !pending.get() {
                                    return Err("Target changed".to_owned());
                                }
                                let items = batch
                                    .iter()
                                    .map(|id| LearningItem::Vocabulary(id.as_i32()))
                                    .collect();
                                let value = repository
                                    .query_rows::<TargetProgress>(LearningQuery::Membership {
                                        items,
                                    })
                                    .await
                                    .map_err(|error| error.to_string())?
                                    .into_iter()
                                    .next()
                                    .ok_or("Missing target membership")?;
                                progress.total += value.total;
                                progress.recognized += value.recognized;
                            }
                            Ok(progress)
                        }
                        .await;
                        if pending.get() {
                            snapshot.set(Some((target, revision, result)));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    let state = match (target, paused, &*snapshot) {
        (None, _, _) => TargetState::Unselected,
        (_, true, _) => TargetState::Loading,
        (Some(target), false, Some((loaded, loaded_revision, result)))
            if target == *loaded && revision.0 == *loaded_revision =>
        {
            match result {
                Ok(value) => TargetState::Ready(value.clone()),
                Err(error) => TargetState::Failed(error.clone()),
            }
        }
        _ => TargetState::Loading,
    };
    let select = Callback::from(move |target: Option<HskLevel>| {
        let bus = bus.clone();
        let notifications = notifications.clone();
        let preferences = preferences.clone();
        spawn_local(async move {
            match preferences
                .update(|settings| {
                    settings.learning_target =
                        target.map(|level| (level.system().number(), level.as_i32() as u8))
                })
                .await
            {
                Ok(()) => bus.configuration.publish(),
                Err(error) => {
                    notifications.error(format!("Could not save learning target: {error}"))
                }
            }
        });
    });
    html! { <ContextProvider<LearningTargetContext> context={LearningTargetContext { target, state, select }}>{props.children.clone()}</ContextProvider<LearningTargetContext>> }
}

#[function_component(TargetSelector)]
pub fn target_selector() -> Html {
    let context = use_context::<LearningTargetContext>().expect("Learning target provider");
    let selected = context
        .target
        .map(|level| format!("{}:{}", level.system().number(), level.as_i32()))
        .unwrap_or_default();
    let onchange = {
        let select = context.select.clone();
        Callback::from(move |value: AttrValue| {
            let target = value
                .split_once(':')
                .and_then(|(system, level)| {
                    HskSystem::from_code(system).zip(level.parse::<i32>().ok())
                })
                .and_then(|pair| HskLevel::try_from(pair).ok());
            select.emit(target);
        })
    };
    html! {
        <div
            class="space-y-2"
            data-learning-target=""
        >
            <label class="flex flex-wrap items-center justify-between gap-2 text-sm"><span>{"HSK vocabulary target"}</span><SelectField label="HSK vocabulary target" class="text-sm" value={selected} on_change={onchange}
                options={once(SelectOption::new("", "No target")).chain(HskSystem::ALL.into_iter().flat_map(|system| system.levels().iter().copied()).map(|level| SelectOption::new(format!("{}:{}", level.system().number(), level.as_i32()), level.badge_label()))).collect::<Vec<_>>()} /></label>
            {match context.state {
                TargetState::Unselected => Html::default(),
                TargetState::Loading => html! {
                    <p
                        class={Typography::Caption.class()}
                        role="status"
                    >
                        {"Loading target progress…"}
                    </p>
                },
                TargetState::Failed(error) => html! {
                    <p
                        class={Typography::Caption.class()}
                        role="alert"
                    >
                        {error}
                    </p>
                },
                TargetState::Ready(value) => match value.percentage() {
                    Some(percent) => html! {
                        <>
                            <p class="text-sm tabular-nums">
                                {format!("{} / {} recognized · {:.0}%", value.recognized, value.total, percent)}
                            </p>
                            <div class="h-2 overflow-hidden rounded-full bg-raised">
                                <div
                                    class="h-full rounded-full bg-accent"
                                    style={format!("width:{percent}%")}
                                />
                            </div>
                        </>
                    },
                    None => html! {
                        <p class={Typography::Caption.class()}>
                            {"No dictionary entries for this target."}
                        </p>
                    },
                }
            }}
            <p class={Typography::Caption.class()}>{"Recognition of dictionary entries in this HSK band, not overall proficiency."}</p>
        </div>
    }
}
