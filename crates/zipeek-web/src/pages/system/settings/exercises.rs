use crate::{hooks::use_app_environment, preferences::ExerciseHanziSize};
use yew::prelude::*;

#[function_component(ExerciseSettings)]
pub(super) fn exercise_settings() -> Html {
    let environment = use_app_environment();
    let size = use_state(|| environment.preferences.read().exercise_hanzi_size);
    let error = use_state(|| None::<String>);
    let choose = {
        let preferences = environment.preferences.clone();
        let size = size.clone();
        let error = error.clone();
        Callback::from(move |value: ExerciseHanziSize| {
            match preferences.update(|settings| settings.exercise_hanzi_size = value) {
                Ok(()) => { size.set(value); error.set(None); }
                Err(message) => error.set(Some(message)),
            }
        })
    };
    html! {
        <section class="space-y-5 rounded-2xl border border-line bg-surface p-6" data-settings-exercises="">
            <h2 class="text-xl font-semibold">{"Exercises"}</h2>
            <p class="text-sm text-muted">{"Choose the Hanzi size used in sentence exercises. Dictionary text and pinyin visibility are unaffected."}</p>
            <fieldset class="space-y-3"><legend class="font-semibold">{"Hanzi text size"}</legend>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                    {for ExerciseHanziSize::ALL.into_iter().map(|(value, label)| {
                        let choose = choose.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! { <button type="button" aria-pressed={(*size == value).to_string()} {onclick} class={classes!("rounded-lg border px-3 py-3", if *size == value {"border-accent bg-accent-soft"} else {"border-line bg-raised"})}>{label}</button> }
                    })}
                </div>
            </fieldset>
            <div class="space-y-2 rounded-xl border border-line p-5 text-center">
                <p lang="zh-Hans" class={classes!(size.prompt_class(), "leading-relaxed")}>{"我正在学习中文。"}</p>
                <p class="text-sm text-muted">{"wǒ zhèngzài xuéxí zhōngwén"}</p>
                <div class="flex flex-wrap justify-center gap-2">{for ["我", "正在", "学习", "中文"].into_iter().map(|word| html! { <span lang="zh-Hans" class={classes!(size.tile_class(), "rounded-lg border border-line bg-raised px-3 py-2")}>{word}</span> })}</div>
            </div>
            if let Some(message) = error.as_ref() { <p role="alert">{message}</p> }
        </section>
    }
}
