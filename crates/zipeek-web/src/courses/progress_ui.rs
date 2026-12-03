use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::use_native_database;
use std::{cell::Cell,rc::Rc};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::learning::queries::LearningQuery;
use zipeek_pedagogy::learning::LearningItem;
use crate::statistics::query_learning_history;

#[derive(Clone,PartialEq,Deserialize)]
struct CourseProgress {total:usize,encountered:usize,practised:usize,recognized:usize}

#[derive(Properties,PartialEq)]
pub struct CourseLearningProgressProps {pub members:Vec<LearningItem>}

#[function_component(CourseLearningProgress)]
pub fn course_learning_progress(props:&CourseLearningProgressProps)->Html {
    let cap_document = use_browser_document();
    let cap_native_database = use_native_database();
    let progress=use_state(||None::<Result<CourseProgress,String>>);
    {let database=cap_native_database.clone();let document=cap_document.clone();let progress=progress.clone();use_effect_with(props.members.clone(),move |members|{
        let alive=Rc::new(Cell::new(true));let active=alive.clone();let members=members.clone();progress.set(None);
        spawn_local(async move {
            let result=query_learning_history(&database,&document,LearningQuery::Membership {items:members}).await.and_then(|rows|rows.into_iter().next().ok_or_else(||"Missing course progress".into())).and_then(|row|serde_json::from_value(row).map_err(|error|error.to_string()));
            if active.get(){progress.set(Some(result));}
        });move||alive.set(false)
    });}
    html!{<div class="rounded-lg border border-line bg-raised p-3 text-xs text-muted" data-course-learning-progress="">{match &*progress {
        None=>html!{<span role="status">{"Loading course evidence..."}</span>},Some(Err(error))=>html!{<span role="alert">{error}</span>},Some(Ok(progress))=>html!{<><p>{format!("{} members: {} encountered, {} practised, {} recognized",progress.total,progress.encountered,progress.practised,progress.recognized)}</p><p class="mt-1">{"Acquisition and learning evidence are separate."}</p></>},
    }}</div>}
}
