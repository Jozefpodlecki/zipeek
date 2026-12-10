use super::targets::TARGETS;
use crate::app::Route;
use yew::prelude::*;
use yew_router::prelude::Link;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct HanziTargetPickerProps {
    pub selected: usize,
    pub on_target: Callback<usize>,
}

#[function_component(HanziTargetPicker)]
pub fn hanzi_target_picker(props: &HanziTargetPickerProps) -> Html {
    let target = props.selected;
    let on_target = props.on_target.clone();
    html! {

            <aside
                class="rounded-2xl border border-line bg-surface p-5 space-y-4"
            >
            <h2
                class={Typography::SectionTitle.class()}
            >
                {"Choose a character"}
            </h2>
            <div
                class="grid grid-cols-4 gap-2"
            >
                {for TARGETS.iter().enumerate().map(|(index, (hanzi, _, _))| {
                    let on_target = on_target.clone();
                    let on_select_hanzi = Callback::from(move |_| on_target.emit(index));
                    let element_classes_1 = classes!(
                                    "aspect-square",
                                    "rounded-lg",
                                    "border",
                                    "text-2xl",
                                    "font-semibold",
                                    if target == index {"border-accent"} else {"border-line"},
                                    if target == index {"bg-accent-soft"} else {"bg-raised"},
                                    if target == index {"text-ink"} else {"text-muted"},
                                    (target != index).then_some("hover:text-ink"),
                                );
                    html! {
                        <Button key={*hanzi} pressed={(target == index).to_string()} on_click={on_select_hanzi} class={element_classes_1} data={DataAttributes::default().with("data-action", "select-hanzi").with("data-hanzi-target", index.to_string())}>
                            <>{hanzi}</>
                        </Button>}
                })}
            </div>
            <div
                class="rounded-xl border border-line bg-raised p-4 text-sm text-muted space-y-2"
            >
                <p
                    class="font-semibold text-ink"
                >
                    {"Practice mode"}
                </p>
                <p>
                    {"Trace the highlighted stroke from its starting point. Accepted strokes snap to the reference shape."}
                </p>
                <p>
                    {"Stroke order, direction, shape and position are checked. Missing reference data prevents grading."}
                </p>
            </div>
        </aside>
    }
}

pub fn standalone_header() -> Html {
    html! {
        <header class="space-y-2">
            <div class="flex items-center gap-3">
                <h1 class={Typography::PageTitle.class()}>{"Hanzi Writing"}</h1>
                <span class="rounded-full border border-line px-3 py-1 text-xs text-muted">{"Guided stroke practice"}</span>
            </div>
            <p class="text-muted">{"Follow each stroke in order. Accurate strokes snap to the reference; misplaced strokes are rejected."}</p>
            <Link<Route> to={Route::PracticeSetup} classes="inline-flex text-sm font-semibold text-accent hover:underline">{"Back to Practice"}</Link<Route>>
        </header>
    }
}

pub fn target_summary(character: &str, pinyin: &str, meaning: &str) -> Html {
    html! {
        <div class="flex items-center justify-between gap-3">
            <div>
                <p class="text-xs font-semibold uppercase tracking-wider text-muted">{"Draw this character"}</p>
                <p lang="zh-Hans" class="text-4xl font-semibold">{character.to_owned()}</p>
            </div>
            <div class="text-right">
                <p class="font-medium text-accent">{pinyin.to_owned()}</p>
                <p class={Typography::BodyMuted.class()}>{meaning.to_owned()}</p>
            </div>
        </div>
    }
}
