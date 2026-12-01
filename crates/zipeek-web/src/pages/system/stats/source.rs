use serde::{Deserialize, de::DeserializeOwned};
use web_sys::Document;
use zipeek_db::{contracts::HistoryRow, learning::queries::{LearningQuery,ReportingPeriod}};
use zipeek_services::database::DatabaseService;
use zipeek_pedagogy::learning::{LearningEvent,LearningEventKind};
use crate::services::learning_history;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DashboardTab { Overview,Activity,Vocabulary,Characters,Grammar,Skills,Games,Review,History,Insights }
impl DashboardTab {
    pub const ALL:[Self;10]=[Self::Overview,Self::Activity,Self::Vocabulary,Self::Characters,Self::Grammar,Self::Skills,Self::Games,Self::Review,Self::History,Self::Insights];
    pub const fn label(self)->&'static str {match self {Self::Overview=>"Overview",Self::Activity=>"Activity",Self::Vocabulary=>"Vocabulary",Self::Characters=>"Characters & radicals",Self::Grammar=>"Grammar",Self::Skills=>"Skills",Self::Games=>"Games",Self::Review=>"Review",Self::History=>"History",Self::Insights=>"Insights"}}
    pub const fn key(self)->&'static str {match self {Self::Overview=>"overview",Self::Activity=>"activity",Self::Vocabulary=>"vocabulary",Self::Characters=>"characters",Self::Grammar=>"grammar",Self::Skills=>"skills",Self::Games=>"games",Self::Review=>"review",Self::History=>"history",Self::Insights=>"insights"}}
}

#[derive(Clone,Debug,Default,PartialEq,Deserialize)]
pub struct Overview {pub sessions:usize,pub attempts:usize,pub assessed:usize,pub correct:usize,pub active_days:usize,pub games:usize,pub study_sets:usize,pub items:usize}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct ActivityBucket {pub day:String,pub events:usize,pub sessions:usize,pub games:usize,pub attempts:usize,pub assessed:usize,pub correct:usize}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct ItemRow {pub domain:String,pub item_id:String,pub label:String,pub observations:usize,pub correct:usize,pub mistakes:usize,pub assisted:usize,pub last_seen_ms:f64}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct SkillRow {pub name:String,pub observations:usize,pub correct:usize,pub items:usize}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct GameRow {pub name:String,pub sessions:usize,pub rounds:usize,pub correct:usize}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct ExerciseRow {pub name:String,pub attempts:usize,pub assessed:usize,pub correct:usize}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct RecognitionBucket {pub domain:String,pub stage:usize,pub items:usize}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct RecognitionRow {pub domain:String,pub item_id:String,pub stage:usize,pub acquired:bool,pub needs_review:bool,pub last_qualified_day:Option<String>,pub current_correct:usize,pub projected_at_ms:f64,pub interrupted:bool}
#[derive(Clone,Debug,PartialEq,Deserialize)]
pub struct StudySetRow {pub set_id:String,pub title:String,pub set_kind:String,pub item_count:usize,pub completed_at_ms:f64}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct SectionPayload {
    pub overview:Overview,pub activity:Vec<ActivityBucket>,pub items:Vec<ItemRow>,pub skills:Vec<SkillRow>,
    pub games:Vec<GameRow>,pub exercises:Vec<ExerciseRow>,pub recognition:Vec<RecognitionBucket>,
    pub recognition_items:Vec<RecognitionRow>,pub sets:Vec<StudySetRow>,pub history:Vec<LearningEvent>,
}

#[derive(Clone)]
pub struct RecordedStatisticsSource {pub database:DatabaseService,pub document:Document}

pub trait StatisticsQuerySource {
    async fn query<T:DeserializeOwned>(&self,query:LearningQuery)->Result<Vec<T>,String>;
}
impl StatisticsQuerySource for RecordedStatisticsSource {
    async fn query<T:DeserializeOwned>(&self,query:LearningQuery)->Result<Vec<T>,String> {
        learning_history::query(&self.database,&self.document,query).await?.into_iter()
            .map(|row|serde_json::from_value(row).map_err(|error|format!("Invalid statistics response: {error}"))).collect()
    }
}
pub trait StatisticsSource:StatisticsQuerySource {
    async fn load(&self,tab:DashboardTab,period:ReportingPeriod,offset:usize,before:Option<(i64,String)>)->Result<SectionPayload,String>;
}
impl StatisticsSource for RecordedStatisticsSource {
    async fn load(&self,tab:DashboardTab,period:ReportingPeriod,offset:usize,before:Option<(i64,String)>)->Result<SectionPayload,String> {
        let mut payload=SectionPayload::default();
        let now=chrono::Utc::now().timestamp_millis();
        payload.overview=self.query::<Overview>(LearningQuery::Overview {period:period.clone()}).await?.into_iter().next().ok_or("Missing statistics totals")?;
        match tab {
            DashboardTab::Overview|DashboardTab::Activity|DashboardTab::Insights=>{
                payload.activity=self.query(LearningQuery::Activity {period:period.clone()}).await?;
                payload.exercises=self.query(LearningQuery::Exercises {period:period.clone()}).await?;
                payload.skills=self.query(LearningQuery::Skills {period:period.clone()}).await?;
            }
            DashboardTab::Vocabulary|DashboardTab::Characters|DashboardTab::Grammar|DashboardTab::Review=>{
                let domain=match tab {DashboardTab::Vocabulary=>Some("vocabulary"),DashboardTab::Characters=>Some("hanzi"),DashboardTab::Grammar=>Some("grammar"),_=>None};
                payload.items=self.query(LearningQuery::Items {period:period.clone(),domain:domain.map(str::to_owned),offset}).await?;
                if tab==DashboardTab::Characters {
                    payload.items.extend(self.query::<ItemRow>(LearningQuery::Items {period:period.clone(),domain:Some("radical".into()),offset}).await?);
                    payload.sets=self.query(LearningQuery::StudySets {period:period.clone()}).await?;
                }
                if tab!=DashboardTab::Grammar {
                    for domain in if tab==DashboardTab::Vocabulary {vec!["vocabulary"]}else if tab==DashboardTab::Characters {vec!["hanzi"]}else{vec!["vocabulary","hanzi"]} {
                        payload.recognition_items.extend(self.query::<RecognitionRow>(LearningQuery::RecognitionItems {as_of_ms:now,domain:domain.into(),offset}).await?);
                    }
                }
            }
            DashboardTab::Skills=>payload.skills=self.query(LearningQuery::Skills {period:period.clone()}).await?,
            DashboardTab::Games=>payload.games=self.query(LearningQuery::Games {period:period.clone()}).await?,
            DashboardTab::History=>{
                let rows=self.query::<HistoryRow>(LearningQuery::History {period:period.clone(),before}).await?;
                payload.history=rows.into_iter().map(|row|LearningEvent::decode(&row.evidence).map_err(|error|error.to_string())).collect::<Result<_,_>>()?;
            }
        }
        if matches!(tab,DashboardTab::Overview|DashboardTab::Vocabulary|DashboardTab::Characters|DashboardTab::Insights) {
            payload.recognition=self.query(LearningQuery::Recognition {as_of_ms:now}).await?;
        }
        Ok(payload)
    }
}

pub fn activity_title(event:&LearningEvent)->String {
    match &event.activity {
        LearningEventKind::Practice {attempts}=>format!("Practice: {} attempts",attempts.len()),
        LearningEventKind::Game(result)=>format!("{}: {} of {} rounds correct",result.game().title(),result.correct_rounds(),result.round_count()),
        LearningEventKind::StudySet(set)=>format!("Acquired {}: {} items",set.title,set.items.len()),
    }
}

