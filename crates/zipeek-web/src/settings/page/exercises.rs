use crate::settings::preferences::ExerciseHanziSize;
use crate::settings::preferences::ExerciseHanziSpacing;
use crate::settings::preferences::ExerciseTypography;
use crate::settings::use_preferences_service;
use yew::prelude::*;

#[function_component(ExerciseSettings)]
pub fn exercise_settings() -> Html {
    let cap_preferences = use_preferences_service();
    let size = use_state(|| cap_preferences.read().exercise_hanzi_size);
    let spacing = use_state(|| cap_preferences.read().exercise_hanzi_spacing);
    let ambient = use_state(|| cap_preferences.read().ambient_practice_vocabulary);
    let error = use_state(|| None::<String>);
    let choose = {
        let preferences = cap_preferences.clone();
        let size = size.clone();
        let error = error.clone();
        Callback::from(move |value: ExerciseHanziSize| {
            match preferences.update(|settings| settings.exercise_hanzi_size = value) {
                Ok(()) => {
                    size.set(value);
                    error.set(None);
                }
                Err(message) => error.set(Some(message)),
            }
        })
    };
    let choose_spacing = {
        let preferences = cap_preferences.clone();
        let spacing = spacing.clone();
        let error = error.clone();
        Callback::from(move |value: ExerciseHanziSpacing| {
            match preferences.update(|settings| settings.exercise_hanzi_spacing = value) {
                Ok(()) => {
                    spacing.set(value);
                    error.set(None);
                }
                Err(message) => error.set(Some(message)),
            }
        })
    };
    let toggle_ambient = {
        let preferences = cap_preferences.clone();
        let ambient = ambient.clone();
        let error = error.clone();
        Callback::from(move |event: Event| {
            let input = event.target_unchecked_into::<web_sys::HtmlInputElement>();
            let value = input.checked();
            match preferences.update(|settings| settings.ambient_practice_vocabulary = value) {
                Ok(()) => {
                    ambient.set(value);
                    error.set(None);
                }
                Err(message) => {
                    input.set_checked(*ambient);
                    error.set(Some(message));
                }
            }
        })
    };
    let typography = ExerciseTypography {
        size: *size,
        spacing: *spacing,
    };
    html! {
        <section class="space-y-5 rounded-2xl border border-line bg-surface p-6" data-settings-exercises="">
            <h2 class="text-xl font-semibold">{"Exercises"}</h2>
            <p class="text-sm text-muted">{"Choose Hanzi size and character spacing for exercise text. Dictionary text and pinyin visibility are unaffected."}</p>
            <fieldset class="space-y-3"><legend class="font-semibold">{"Hanzi text size"}</legend>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                    {for ExerciseHanziSize::ALL.into_iter().map(|(value, label)| {
                        let choose = choose.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! { <button type="button" aria-pressed={(*size == value).to_string()} {onclick} class={classes!("rounded-lg", "border", "px-3", "py-3", if *size == value {"border-accent bg-accent-soft"} else {"border-line bg-raised"})}>{label}</button> }
                    })}
                </div>
            </fieldset>
            <fieldset class="space-y-3"><legend class="font-semibold">{"Hanzi character spacing"}</legend>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                    {for ExerciseHanziSpacing::ALL.into_iter().map(|(value, label)| {
                        let choose = choose_spacing.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! { <button type="button" aria-pressed={(*spacing == value).to_string()} {onclick} class={classes!("rounded-lg", "border", "px-3", "py-3", if *spacing == value {"border-accent bg-accent-soft"} else {"border-line bg-raised"})}>{label}</button> }
                    })}
                </div>
            </fieldset>
            <div class="space-y-2 rounded-xl border border-line p-5 text-center">
                <p lang="zh-Hans" class={typography.prompt()}>{"我正在学习中文。"}</p>
                <p class="text-sm text-muted">{"wǒ zhèngzài xuéxí zhōngwén"}</p>
                <div class="flex flex-wrap justify-center gap-2">{for ["我", "正在", "学习", "中文"].into_iter().map(|word| html! { <span lang="zh-Hans" class={classes!(typography.tile(), "rounded-lg", "border", "border-line", "bg-raised", "px-3", "py-2")}>{word}</span> })}</div>
            </div>
            <label class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm">
                <span>{"Ambient vocabulary during practice"}</span>
                <input type="checkbox" checked={*ambient} onchange={toggle_ambient} class="size-4 accent-accent" />
            </label>
            if let Some(message) = error.as_ref() { <p role="alert">{message}</p> }
        </section>
    }
}
