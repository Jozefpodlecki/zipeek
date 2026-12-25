use super::{StudioMode, availability::*};
use crate::{recognition::RecognizeHanziPage, write_page::WriteHanziPage};
use zipeek_plugin_web::contexts::browser::use_scroller;
use zipeek_plugin_web::presentation::InlineError;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct HanziStudioProps {
    pub mode: StudioMode,
}

#[function_component(HanziStudio)]
pub fn hanzi_studio(props: &HanziStudioProps) -> Html {
    let mode = props.mode;
    let scroller = use_scroller();
    use_effect_with(mode, move |_| scroller.to_top());
    let (availability, retry) = use_availability();
    let panel = match availability {
        Availability::Loading => html! {
            <p
                role="status"
                data-studio-availability="loading"
                class="text-sm text-muted"
            >
                {"Checking dictionary data…"}
            </p>
        },
        Availability::Failed(error) => html! {
            <div data-studio-availability="failed">
                <InlineError
                    message="Could not check Hanzi data"
                    code="HANZI_AVAILABILITY"
                    details={error.to_string()}
                    on_retry={Some(retry)}
                />
            </div>
        },
        Availability::Ready(coverage) => match mode {
            StudioMode::Write if coverage.can_write() => html! { <WriteHanziPage /> },
            StudioMode::Write => html! {
                <p
                    role="status"
                    data-studio-availability="unavailable"
                    class="rounded-xl border border-line bg-surface p-3 text-sm text-muted"
                >
                    {"Guided writing requires vocabulary and handwriting references in the dictionary."}
                </p>
            },
            StudioMode::Recognize => html! {
                <RecognizeHanziPage strokes_available={coverage.can_recognize_strokes()} />
            },
        },
    };
    html! {
        <section
            data-component="hanzi-studio"
            data-studio-mode={mode.key()}
            class="mx-auto flex w-full min-w-0 max-w-7xl flex-col gap-3"
        >
            <header class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line bg-surface px-3 py-2">
                <h1 class="flex min-w-0 items-center gap-2 text-lg font-semibold text-ink">
                    <Icon
                        data={IconData::LUCIDE_PEN_TOOL}
                        width="20px"
                        height="20px"
                        class="shrink-0"
                    />
                    {"Hanzi Studio"}
                </h1>
                <nav
                    class="flex shrink-0 gap-1"
                    aria-label="Hanzi Studio mode"
                >
                    {for StudioMode::ALL.into_iter().map(|item| {
                        let selected = item == mode;
                        let class = classes!(
                            "inline-flex",
                            "size-11",
                            "items-center",
                            "justify-center",
                            "rounded-lg",
                            "border",
                            "focus-visible:outline-2",
                            "focus-visible:outline-brand-action",
                            if selected { "border-accent bg-brand-action text-white" } else { "border-line bg-raised text-muted hover:text-ink" },
                        );
                        let on_click = Callback::from(move |event: MouseEvent| {
                            if selected {
                                event.prevent_default();
                            }
                        });
                        html! {
                            <a
                                key={item.key()}
                                href={item.href()}
                                class={class}
                                title={item.label()}
                                aria-label={item.label()}
                                aria-current={selected.then_some("page")}
                                data-studio-select={item.key()}
                                onclick={on_click}
                            >
                                <Icon
                                    data={item.icon()}
                                    width="21px"
                                    height="21px"
                                />
                            </a>
                        }
                    })}
                </nav>
            </header>
            {panel}
        </section>
    }
}
