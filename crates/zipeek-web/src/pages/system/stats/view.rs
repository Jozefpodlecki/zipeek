use std::{cell::Cell,rc::Rc,collections::BTreeMap};
use chrono::{DateTime,Datelike,Duration,NaiveDate,Utc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon,IconData};
use zipeek_db::learning::queries::ReportingPeriod;
use crate::{hooks::use_app_environment,components::learning_simulator_task::{SimulatorTaskContext,TaskPhase}};
use super::source::{DashboardTab,RecordedStatisticsSource,StatisticsSource,SectionPayload,activity_title,ItemRow};

const CONTROL:&str="min-h-10 rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";
const CARD:&str="rounded-xl border border-line bg-surface p-4";

#[derive(Clone,PartialEq)]
enum LoadState {Loading,Failed(String),Ready(Rc<SectionPayload>)}

#[function_component(RecordedStatistics)]
pub fn recorded_statistics()->Html {
    let environment=use_app_environment();
    let simulator=use_context::<SimulatorTaskContext>();
    let phase=simulator.map(|context|context.state.phase);
    let tab=use_state(||DashboardTab::Overview);
    let days=use_state(||0i64);
    let offset=use_state(||0usize);
    let cursor=use_state(||None::<(i64,String)>);
    let revision=use_state(||0u32);
    let state=use_state(||LoadState::Loading);
    { let notifications=environment.notifications.learning.clone(); let revision=revision.clone(); use_effect_with((),move |_| {let subscription=notifications.subscribe(move ||revision.set(revision.wrapping_add(1))); move||drop(subscription)}); }
    {
        let state=state.clone();
        let source=RecordedStatisticsSource {database:environment.services.database(),document:environment.document.clone()};
        use_effect_with((*tab,*days,*offset,(*cursor).clone(),*revision,phase),move |(tab,days,offset,cursor,_,phase)|{
            let alive=Rc::new(Cell::new(true));
            if !matches!(phase,Some(TaskPhase::Running|TaskPhase::Stopping)) {
                state.set(LoadState::Loading);
                let period=ReportingPeriod {start_ms:if *days==0 {None}else{Some((Utc::now()-Duration::days(*days)).timestamp_millis())},end_ms:None};
                let (tab,offset,cursor)=(*tab,*offset,cursor.clone());
                let active=alive.clone();
                spawn_local(async move {
                    let result=source.load(tab,period,offset,cursor).await;
                    if active.get() {state.set(match result {Ok(data)=>LoadState::Ready(Rc::new(data)),Err(error)=>LoadState::Failed(error)});}
                });
            }
            move||alive.set(false)
        });
    }
    let refresh={let revision=revision.clone();Callback::from(move|_:MouseEvent|revision.set(revision.wrapping_add(1)))};
    let next={let offset=offset.clone();let cursor=cursor.clone();let state=state.clone();Callback::from(move|_:MouseEvent|{
        if let LoadState::Ready(data)=&*state {if let Some(last)=data.history.last(){cursor.set(Some((last.completed_at.utc_ms,last.id.0.clone())));}}
        offset.set(*offset+100);
    })};
    let first={let offset=offset.clone();let cursor=cursor.clone();Callback::from(move|_:MouseEvent|{offset.set(0);cursor.set(None);})};
    html! {
        <section class="space-y-4" data-stats-recorded-activity="">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div><h1 class="text-xl font-semibold text-ink">{"Learning statistics"}</h1><p class="text-sm text-muted">{"Your recorded activity and learning evidence"}</p></div>
                <button type="button" class={CONTROL} onclick={refresh} aria-label="Refresh statistics"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18" height="18" /></button>
            </header>
            <nav class="flex flex-wrap gap-2" aria-label="Statistics sections">
                {for DashboardTab::ALL.map(|target|{
                    let selected=*tab==target;
                    let (tab,offset,cursor)=(tab.clone(),offset.clone(),cursor.clone());
                    let select=Callback::from(move|_:MouseEvent|{tab.set(target);offset.set(0);cursor.set(None);});
                    html!{<button type="button" class={classes!(CONTROL,selected.then_some("border-accent bg-raised font-semibold"))} aria-pressed={selected.to_string()} data-stats-tab={target.key()} onclick={select}>{target.label()}</button>}
                })}
            </nav>
            <div class="flex flex-wrap items-center gap-2" aria-label="Reporting period">
                {for [(30,"30 days"),(90,"90 days"),(0,"All time")].map(|(value,label)|{
                    let selected=*days==value;
                    let (days,offset,cursor)=(days.clone(),offset.clone(),cursor.clone());
                    let select=Callback::from(move|_:MouseEvent|{days.set(value);offset.set(0);cursor.set(None);});
                    html!{<button type="button" class={CONTROL} aria-pressed={selected.to_string()} onclick={select}>{label}</button>}
                })}
                <span class="text-xs text-muted">{"Activity uses the local day recorded with each event. Recognition is lifetime evidence."}</span>
            </div>
            if matches!(phase,Some(TaskPhase::Running|TaskPhase::Stopping)) {<p role="status" class={CARD}>{"Learning Simulator is recording. Statistics will refresh when it stops."}</p>}
            <section class="space-y-4" data-stats-recorded-panel={tab.key()} aria-label={tab.label()}>
                if *tab == DashboardTab::Grammar { <super::grammar_catalogue::GrammarCatalogueExplorer /> }
                {match &*state {
                    LoadState::Loading=>html!{<p class={CARD} role="status" aria-live="polite">{"Loading recorded statistics..."}</p>},
                    LoadState::Failed(error)=>html!{<div class={CARD} role="alert"><p class="text-ink">{error}</p><p class="mt-2 text-sm text-muted">{"Use Refresh to retry."}</p></div>},
                    LoadState::Ready(data)=>html!{<StatisticsSection tab={*tab} data={data.clone()} />},
                }}
            </section>
            if matches!(*tab,DashboardTab::History|DashboardTab::Vocabulary|DashboardTab::Characters|DashboardTab::Grammar|DashboardTab::Review) {
                <div class="flex gap-2"><button class={CONTROL} type="button" onclick={first} disabled={*offset==0}>{"First page"}</button><button class={CONTROL} type="button" onclick={next} disabled={!matches!(&*state,LoadState::Ready(data) if data.history.len()==100 || data.items.len()>=100)}>{"Next page"}</button><span class="self-center text-sm text-muted">{format!("Page {}",*offset/100+1)}</span></div>
            }
        </section>
    }
}

#[derive(Properties,PartialEq)]
struct SectionProps {tab:DashboardTab,data:Rc<SectionPayload>}

#[function_component(StatisticsSection)]
fn statistics_section(props:&SectionProps)->Html {
    let data=&props.data;
    let review_focus = use_app_environment().preferences.read().review_focus;
    let empty=data.overview.sessions+data.overview.games+data.overview.study_sets==0;
    html! {
        <div class="space-y-4">
            if empty {<div class={CARD}><h2 class="font-semibold text-ink">{"No recorded activity in this period"}</h2><p class="mt-2 text-sm text-muted">{"Enable learning-history recording in Settings and complete Practice or a game to build your learning history."}</p></div>}
            {match props.tab {
                DashboardTab::Overview=>html!{<>
                    <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">{for [
                        ("Practice sessions",data.overview.sessions),("Exercise attempts",data.overview.attempts),("Active days",data.overview.active_days),("Assessed items",data.overview.items),
                        ("Assessed attempts",data.overview.assessed),("Correct outcomes",data.overview.correct),("Game sessions",data.overview.games),("Study-set acquisitions",data.overview.study_sets),
                    ].map(|(label,value)|html!{<div class={CARD}><p class="text-xs text-muted">{label}</p><p class="mt-2 text-2xl font-semibold tabular-nums text-ink">{value}</p></div>})}</div>
                    <ActivityChart data={data.clone()} /><RecognitionSummary data={data.clone()} />
                </>},
                DashboardTab::Activity=>html!{<><ActivityChart data={data.clone()} /><div class={CARD}><h2 class="font-semibold text-ink">{"Exercises"}</h2>{for data.exercises.iter().map(|row|html!{<div class="flex justify-between gap-4 border-b border-line py-3"><span>{zipeek_exercises::definition::exercise_title(&row.name)}</span><span class="text-sm text-muted">{format!("{} attempts, {} assessed, {} correct",row.attempts,row.assessed,row.correct)}</span></div>})}</div></>},
                DashboardTab::Vocabulary|DashboardTab::Characters|DashboardTab::Grammar=>html!{<>
                    if props.tab!=DashboardTab::Grammar {<RecognitionSummary data={data.clone()} />}
                    if props.tab==DashboardTab::Grammar {<p class="text-sm text-muted">{"Grammar shows assessed observations and repeated practice. Verified grammar mastery has no established evaluator contract."}</p>}
                    <ItemTable items={data.items.clone()} />
                    if !data.sets.is_empty() {<div class={CARD}><h2 class="font-semibold">{"Study-set acquisitions"}</h2>{for data.sets.iter().map(|set|html!{<p class="mt-2 text-sm text-muted">{format!("{}: {} {} items",set.title,set.item_count,set.set_kind)}</p>})}</div>}
                    if !data.recognition_items.is_empty() {<div class={CARD}><h2 class="font-semibold">{"Recognition progress"}</h2>{for data.recognition_items.iter().map(|item|html!{<p class="mt-2 text-sm text-muted">{format!("{} {}: {}, {} daily credits",human_name(&item.domain),item.item_id,if item.interrupted {"interrupted".into()}else{format!("stage {} of 7",item.stage)},item.current_correct)}</p>})}</div>}
                </>},
                DashboardTab::Skills=>html!{<div class={CARD}><h2 class="font-semibold text-ink">{"Recorded capabilities"}</h2><p class="mt-2 text-sm text-muted">{"Coverage and correctness describe assessed observations. Missing listening, speaking or writing evidence is unknown."}</p>{for data.skills.iter().map(|skill|html!{<div class="flex flex-wrap justify-between gap-2 border-b border-line py-3"><span>{human_name(&skill.name)}</span><span class="text-sm text-muted">{format!("{} items, {} observations, {} correct",skill.items,skill.observations,skill.correct)}</span></div>})}</div>},
                DashboardTab::Games=>html!{<div class={CARD}><h2 class="font-semibold">{"Recorded games"}</h2><p class="mt-2 text-sm text-muted">{"Scores do not establish item recognition. Open History for the saved game-specific result."}</p>{for data.games.iter().map(|game|html!{<div class="flex flex-wrap justify-between gap-2 border-b border-line py-3"><span>{human_name(&game.name)}</span><span class="text-sm text-muted">{format!("{} sessions, {} rounds, {} correct",game.sessions,game.rounds,game.correct)}</span></div>})}</div>},
                DashboardTab::Review=>html!{<>
                    <div class={CARD}><h2 class="font-semibold">{"Review evidence"}</h2><p class="mt-2 text-sm text-muted">{"Calendar-based due dates are unavailable: no production review scheduling policy is defined. The lists below identify separate evidence-based reasons."}</p></div>
                    if review_focus.includes_practice() { <div class={CARD}><h3 class="font-semibold">{"Mistakes and insufficient practice"}</h3>{for data.items.iter().filter(|item|item.mistakes>0 || item.observations<10).map(|item|html!{<p class="mt-2 text-sm text-muted">{format!("{}: {}",item.label,if item.mistakes>0 {format!("{} recorded mistakes",item.mistakes)}else{format!("{} observations; daily recognition requires ten eligible successes",item.observations)})}</p>})}</div> }
                    if review_focus.includes_recognition() { <div class={CARD}><h3 class="font-semibold">{"Interrupted recognition or retention concerns"}</h3>{for data.recognition_items.iter().filter(|item|item.interrupted || item.needs_review).map(|item|html!{<p class="mt-2 text-sm text-muted">{format!("{} {}: {}",human_name(&item.domain),item.item_id,if item.interrupted {"qualifying-day streak interrupted"}else{"mistake after recognition acquisition"})}</p>})}</div> }
                </>},
                DashboardTab::History=>html!{<div class={CARD}><h2 class="font-semibold">{"Learning history"}</h2>{for data.history.iter().map(|event|{
                    let details=serde_json::to_string_pretty(&event.activity).unwrap_or_default();
                    let timestamp=DateTime::<Utc>::from_timestamp_millis(event.completed_at.utc_ms).map(|date|date.format("%d %b %Y %H:%M UTC").to_string()).unwrap_or_else(||"Invalid timestamp".into());
                    html!{<details class="border-b border-line py-3" data-stats-session-id={event.id.0.clone()}><summary class="cursor-pointer text-sm text-ink"><span class="font-semibold">{activity_title(event)}</span><span class="ml-3 text-xs text-muted">{format!("{} ({})",event.completed_at.local_date,event.completed_at.timezone_iana)}</span></summary><p class="mt-2 text-xs text-muted">{format!("{} | {} | {:?}",event.id.0,timestamp,event.source)}</p><pre class="mt-2 max-h-64 overflow-auto whitespace-pre-wrap break-words text-xs text-muted">{details}</pre></details>}
                })}</div>},
                DashboardTab::Insights=>html!{<>
                    <ActivityChart data={data.clone()} />
                    <div class={CARD}><h2 class="font-semibold">{"Evidence insights"}</h2><p class="mt-2 text-sm text-muted">{format!("{} active days; {} assessed attempts. {}",data.overview.active_days,data.overview.assessed,if data.overview.assessed==0 {"Correctness is unknown.".into()}else{format!("Observed correctness: {}%.",data.overview.correct*100/data.overview.assessed)})}</p><p class="mt-2 text-sm text-muted">{format!("{} capabilities have recorded item evidence. Unrecorded capabilities remain unassessed.",data.skills.len())}</p></div>
                    <RecognitionSummary data={data.clone()} />
                </>},
            }}
        </div>
    }
}

#[derive(Properties,PartialEq)]
struct DataProps {data:Rc<SectionPayload>}

#[function_component(RecognitionSummary)]
fn recognition_summary(props:&DataProps)->Html {
    html!{<div class={CARD}><h2 class="font-semibold text-ink">{"Recognition stages"}</h2><p class="mt-1 text-xs text-muted">{"Lifetime qualifying evidence: ten independent successes across three sessions per day, up to four credits per session. Recognition is separate from full proficiency."}</p><div class="mt-3 flex flex-wrap gap-3">{for props.data.recognition.iter().map(|row|html!{<span class="rounded-lg border border-line px-3 py-2 text-sm text-ink">{format!("{}: {} items at {}",human_name(&row.domain),row.items,if row.stage==0 {"no active streak".into()}else{format!("stage {}",row.stage)})}</span>})}</div>if props.data.recognition.is_empty(){<p class="mt-3 text-sm text-muted">{"No qualifying recognition evidence recorded."}</p>}</div>}
}

#[function_component(ActivityChart)]
fn activity_chart(props:&DataProps)->Html {
    let grouping=use_state(||0u8);
    let mut buckets=BTreeMap::<String,(usize,usize,usize,usize)>::new();
    for row in &props.data.activity {
        let date=NaiveDate::parse_from_str(&row.day,"%Y-%m-%d").ok();
        let key=match (*grouping,date) {(1,Some(date))=>format!("{}-W{:02}",date.iso_week().year(),date.iso_week().week()),(2,Some(date))=>date.format("%Y-%m").to_string(),_=>row.day.clone()};
        let totals=buckets.entry(key).or_default();
        totals.0+=row.sessions;totals.1+=row.games;totals.2+=row.assessed;totals.3+=row.correct;
    }
    let max=buckets.values().map(|row|row.0+row.1).max().unwrap_or(1).max(1);
    html!{<div class={CARD} data-stats-activity-chart=""><div class="flex flex-wrap justify-between gap-2"><h2 class="font-semibold">{"Activity over time"}</h2><div class="flex gap-2">{for [(0,"Daily"),(1,"Weekly"),(2,"Monthly")].map(|(value,label)|{let grouping=grouping.clone();let select=Callback::from(move|_:MouseEvent|grouping.set(value));html!{<button class={CONTROL} type="button" onclick={select}>{label}</button>}})}</div></div>
        <p class="mt-2 text-xs text-muted">{"Practice and games, grouped by recorded learner day. Correctness excludes unassessed attempts."}</p>
        <div class="mt-4 max-h-96 space-y-2 overflow-auto">{for buckets.iter().map(|(day,(practice,games,assessed,correct))|{
            let width=(practice+games)*100/max;
            html!{<div class="grid grid-cols-[6rem_1fr] gap-3 text-xs"><span class="text-muted">{day}</span><div><div class="h-3 rounded bg-accent/70" style={format!("width:{width}%")} /><p class="mt-1 text-muted">{format!("{practice} Practice, {games} games; {}",if *assessed==0 {"correctness unknown".into()}else{format!("{}% correct",correct*100/assessed)})}</p></div></div>}
        })}</div>
    </div>}
}

#[derive(Properties,PartialEq)]
struct ItemsProps {items:Vec<ItemRow>}

#[function_component(ItemTable)]
fn item_table(props:&ItemsProps)->Html {
    let search=use_state(String::new);
    let on_search={let search=search.clone();Callback::from(move|event:InputEvent|search.set(event.target_unchecked_into::<HtmlInputElement>().value()))};
    let needle=search.to_lowercase();
    html!{<div class={CARD}><h2 class="font-semibold">{"Item evidence"}</h2><input type="search" aria-label="Filter items on this page" placeholder="Filter this page" class={classes!(CONTROL,"mt-3","w-full")} value={(*search).clone()} oninput={on_search} />
        <div class="mt-3 divide-y divide-line">{for props.items.iter().filter(|row|row.label.to_lowercase().contains(&needle) || row.item_id.contains(&needle)).map(|row|html!{<div class="flex flex-wrap justify-between gap-3 py-3" data-stats-assessed-target={row.label.clone()}><div><p class="font-medium text-ink">{&row.label}</p><p class="text-xs text-muted">{format!("{} {}",human_name(&row.domain),row.item_id)}</p></div><p class="text-sm tabular-nums text-muted">{format!("{} observations, {} correct, {} mistakes, {} assisted",row.observations,row.correct,row.mistakes,row.assisted)}</p></div>})}</div>
        if props.items.is_empty(){<p class="mt-3 text-sm text-muted">{"No item-specific observations in this period. Session completion alone does not establish item proficiency."}</p>}
    </div>}
}

fn human_name(value:&str)->String {value.replace(['-','_']," ").split_whitespace().map(|word|{let mut chars=word.chars();chars.next().map_or_else(String::new,|first|first.to_uppercase().collect::<String>()+chars.as_str())}).collect::<Vec<_>>().join(" ")}


