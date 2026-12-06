use super::pinyin_reference::groups_for;
use crate::platform::storage::use_local_storage;
use crate::shared::ui::use_scroller;

use super::course_data::{pinyin_load_error, pinyin_loading, use_pinyin_lessons};
use super::pinyin_practice::{PINYIN_CHECKS, grade};
use super::progress::CourseProgressStore;
use crate::app::Route;
use crate::courses::PinyinLesson;
use crate::speech::ListenButton;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CourseLessonProps {
    pub lesson: String,
}

pub fn chinese_characters(example: &str) -> String {
    example
        .chars()
        .skip_while(|character| !is_hanzi(*character))
        .take_while(|character| is_hanzi(*character))
        .collect()
}

fn is_hanzi(character: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&character)
}

pub fn example_reading(example: &str) -> Option<AttrValue> {
    let end = example.find(is_hanzi).or_else(|| example.find('='))?;
    let reading = example[..end].trim();
    (!reading.is_empty()).then(|| AttrValue::from(reading.to_owned()))
}

#[function_component(CourseLessonPage)]
pub fn course_lesson_page(props: &CourseLessonProps) -> Html {
    let data = use_pinyin_lessons();
    let lessons = match data {
        None => return pinyin_loading(),
        Some(Err(message)) => return pinyin_load_error(&message),
        Some(Ok(lessons)) => lessons,
    };
    let Some((index, _)) = lessons
        .iter()
        .enumerate()
        .find(|(_, lesson)| lesson.slug == props.lesson)
    else {
        return html! {
            <section role="alert" class="mx-auto max-w-3xl p-6">
                <h1 class="text-2xl font-bold">{"Pinyin lesson not found"}</h1>
                <Link<Route> to={Route::PinyinCourse}>{"Return to Pinyin"}</Link<Route>>
            </section>
        };
    };
    html! { <PinyinLessonContent key={props.lesson.clone()} {index} {lessons} /> }
}

#[derive(Properties, PartialEq)]
struct PinyinLessonContentProps {
    index: usize,
    lessons: Rc<Vec<PinyinLesson>>,
}

#[derive(Clone, Default, PartialEq)]
struct LessonCheck {
    answers: [Option<usize>; 2],
    checking: bool,
    submitted: bool,
    error: Option<String>,
}

enum CheckAction {
    Begin,
    Reset,
    Choose(usize, usize),
    Submit(Option<String>),
}

impl Reducible for LessonCheck {
    type Action = CheckAction;

    fn reduce(self: Rc<Self>, action: CheckAction) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            CheckAction::Begin => next.checking = true,
            CheckAction::Reset => {
                next = Self {
                    checking: true,
                    ..Self::default()
                }
            }
            CheckAction::Choose(index, choice) if !next.submitted => {
                next.answers[index] = Some(choice)
            }
            CheckAction::Choose(_, _) => {}
            CheckAction::Submit(error) => {
                next.submitted = true;
                next.error = error;
            }
        }
        Rc::new(next)
    }
}

#[function_component(PinyinLessonContent)]
fn pinyin_lesson_content(props: &PinyinLessonContentProps) -> Html {
    let course_progress_store = CourseProgressStore::new(use_local_storage());

    let scroller = use_scroller();
    let index = props.index;
    {
        let scroller = scroller.clone();
        use_effect_with(index, move |_| {
            scroller.to_top();
        });
    }
    let lessons = props.lessons.as_ref();
    let lesson = &lessons[index];
    let check = use_reducer_eq(LessonCheck::default);
    let completed = course_progress_store
        .load()
        .ok()
        .is_some_and(|saved| saved.pinyin_passed.contains(&lesson.slug));
    let begin_check = {
        let check = check.clone();
        Callback::from(move |_: MouseEvent| check.dispatch(CheckAction::Begin))
    };
    let reset_check = {
        let check = check.clone();
        Callback::from(move |_: MouseEvent| check.dispatch(CheckAction::Reset))
    };
    let score = grade(index, &check.answers);
    let submit = {
        let check = check.clone();
        let slug = lesson.slug.to_owned();
        let course_progress_store = course_progress_store.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(score) = grade(index, &check.answers) {
                let error = if score == 2 {
                    course_progress_store
                        .update(|saved| saved.mark_pinyin_passed(&slug))
                        .err()
                } else {
                    None
                };
                check.dispatch(CheckAction::Submit(error));
            }
        })
    };
    let questions = &PINYIN_CHECKS[index];
    html! {
        <article data-component="course-lesson" data-pinyin-module={lesson.slug.clone()} class="mx-auto flex w-full max-w-3xl flex-col gap-4 py-3">
            <nav class="flex items-center justify-between gap-3">
                <Link<Route> to={Route::PinyinCourse} classes="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink no-underline"><span class="sr-only">{"Exit lesson"}</span><Icon data={IconData::LUCIDE_X} width="19px" height="19px" /></Link<Route>>
                <span class="text-sm font-semibold text-muted">{format!("Module {} of {}", index + 1, lessons.len())}</span>
            </nav>
            <div class="h-2 overflow-hidden rounded-full bg-raised" role="progressbar" aria-label="Pinyin course progress" aria-valuenow={(index+1).to_string()} aria-valuemin="0" aria-valuemax={lessons.len().to_string()}>
                <div class="h-full bg-brand-action" style={format!("width: {}%", (index+1)*100/lessons.len())}/>
            </div>
            <header class="space-y-2">
                <p class="text-xs font-semibold uppercase tracking-wide text-accent">{"Pinyin pronunciation"}</p>
                <h1 class="text-2xl font-bold sm:text-3xl">{lesson.title.clone()}</h1>
                <p class="text-sm text-muted">{lesson.summary.clone()}</p>
                if completed { <p class="text-sm text-accent" data-pinyin-completed="">{"Written check passed previously"}</p> }
            </header>
            if !check.checking {
                <section class="space-y-3 rounded-2xl border border-line bg-surface p-5 sm:p-7" aria-label="Pinyin explanation">
                    <h2 class="text-lg font-bold">{"Learn the sounds"}</h2>
                    <p class="leading-7">{lesson.explanation.clone()}</p>
                    {if groups_for(index).is_empty() { Html::default() } else { html! {
                        <details class="rounded-xl border border-line bg-raised p-3" aria-label="Pinyin sound reference">
                            <summary class="cursor-theme-pointer text-sm font-semibold">{"Sound reference"}</summary>
                            <div class="mt-3 grid gap-2 sm:grid-cols-2">
                            {for groups_for(index).iter().map(|group| html! {
                                <div class="rounded-lg border border-line bg-raised p-3">
                                    <h3 class="font-semibold">{group.label}</h3>
                                    <p class="mt-2 font-semibold text-accent">{group.symbols}</p>
                                    <p class="mt-2 text-sm text-muted">{group.note}</p>
                                </div>
                            })}
                            </div>
                        </details>
                    }}}
                    <p class="text-sm text-muted">{"Listen uses recorded Mandarin where available and speech synthesis otherwise."}</p>
                    <div class="grid gap-3 sm:grid-cols-2">
                        {for lesson.examples.iter().map(|(example, note)| {
                            let hanzi = chinese_characters(example);
                            html! {
                                <div class="rounded-xl border border-line bg-raised p-4">
                                    <div class="flex items-center justify-between gap-2">
                                        <strong class="text-lg leading-7">{example.clone()}</strong>
                                        if !hanzi.is_empty() { <ListenButton hanzi={hanzi} pinyin={example_reading(example)} compact=true /> }
                                    </div>
                                    <p class="mt-2 text-sm text-muted">{note.clone()}</p>
                                </div>
                            }
                        })}
                    </div>
                    <button type="button" class="rounded-xl bg-brand-action px-5 py-3 font-semibold text-white" onclick={begin_check}>{"Practise what you learned"}</button>
                </section>
            } else {
                <section class="space-y-4 rounded-2xl border border-line bg-surface p-5 sm:p-7" data-pinyin-check="">
                    <h2 class="text-xl font-bold">{"Check your Pinyin"}</h2>
                    <p class="text-sm text-muted">{"These are written recognition checks. They do not assess speech production or listening accuracy."}</p>
                    {for questions.iter().enumerate().map(|(question_index, question)| {
                        let answer = check.answers[question_index];
                        html! {
                            <fieldset class="space-y-2 rounded-xl border border-line bg-raised p-4" key={question_index.to_string()}>
                                <legend class="font-semibold">{format!("{}. {}",question_index+1,question.prompt)}</legend>
                                <div class="grid gap-2 sm:grid-cols-3">
                                    {for question.options.iter().enumerate().map(|(choice, option)| {
                                        let selection = check.clone();
                                        let choose = Callback::from(move |_: MouseEvent| selection.dispatch(CheckAction::Choose(question_index, choice)));
                                        html! {
                                            <button type="button" aria-pressed={(answer == Some(choice)).to_string()} disabled={check.submitted}
                                                class={classes!("rounded-lg", "border", "border-line", "px-3", "py-3", "text-left", "focus-visible:outline", "focus-visible:outline-2", "focus-visible:outline-accent", if answer == Some(choice) {"ring-2 ring-accent"} else {""})}
                                                onclick={choose}>{*option}</button>
                                        }
                                    })}
                                </div>
                                if check.submitted {
                                    <p class="text-sm" role="status">{if answer == Some(question.answer) {"Correct. "} else {"Review needed. "}}{question.explanation}</p>
                                }
                            </fieldset>
                        }
                    })}
                    if check.submitted {
                        <div class="space-y-3" role="status">
                            <p class="font-semibold">{format!("{} of 2 correct",score.unwrap_or_default())}</p>
                            <p class="text-sm text-muted">{if score == Some(2) {"Written recognition check passed. This does not certify spoken pronunciation."} else {"Review the explanation and retry the two questions."}}</p>
                            <button type="button" class="rounded-lg border border-line px-4 py-2" onclick={reset_check}>{"Retry check"}</button>
                        </div>
                    } else {
                        <button type="button" disabled={score.is_none()} onclick={submit} class="rounded-xl bg-brand-action px-5 py-3 font-semibold text-white disabled:opacity-40">{"Check answers"}</button>
                    }
                </section>
            }
            if let Some(message) = &check.error {
                <p role="alert" class="rounded-lg border border-line bg-surface p-3 text-sm">{format!("Progress could not be saved: {message}")}</p>
            }
            <nav class="flex justify-between gap-3 text-sm">
                if index > 0 {
                    <Link<Route> to={Route::CourseLesson { lesson: lessons[index-1].slug.to_owned() }} classes="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface no-underline"><span class="sr-only">{"Previous module"}</span><Icon data={IconData::LUCIDE_ARROW_LEFT} width="19px" height="19px" /></Link<Route>>
                } else { <span/> }
                if index+1 < lessons.len() {
                    <Link<Route> to={Route::CourseLesson { lesson: lessons[index+1].slug.to_owned() }} classes="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface no-underline"><span class="sr-only">{"Next module"}</span><Icon data={IconData::LUCIDE_ARROW_RIGHT} width="19px" height="19px" /></Link<Route>>
                } else {
                    <Link<Route> to={Route::PinyinCourse} classes="rounded-lg border border-line bg-surface px-4 py-2 no-underline">{"Return to Pinyin"}</Link<Route>>
                }
            </nav>
        </article>
    }
}
