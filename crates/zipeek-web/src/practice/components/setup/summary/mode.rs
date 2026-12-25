use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::practice_draft::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties, Clone, PartialEq)]
pub struct ModeProps {
    pub draft: PracticeDraft,
    pub on_length: Callback<SessionLength>,
}

#[function_component(PracticeSummaryMode)]
pub fn practice_summary_mode(props: &ModeProps) -> Html {
    let available = props.draft.supports_local_vocabulary_session();
    html! {
        <section
            class="rounded-xl border border-line bg-raised p-3 space-y-2 sm:p-4"
            data-mode-picker=""
        >
            <h3 class="flex items-center gap-2 font-semibold">
                <Icon
                    data={IconData::LUCIDE_CLOCK}
                    width="19px"
                    height="19px"
                />
                {"Session length"}
            </h3>
            if available {
                <div
                    class={FlowStyle::WrappingRow.class()}
                    data-translation-setup-count={props.draft.translation_session_only().then_some("")}
                >
                    {for [SessionLength::Fixed(5), SessionLength::Fixed(10), SessionLength::Fixed(20), SessionLength::Endless]
                        .into_iter()
                        .map(|length| {
                            let selected = props.draft.length == length;
                            let on_length = props.on_length.clone();
                            let selected_length = length.clone();
                            let on_select = Callback::from(move |_| on_length.emit(selected_length.clone()));
                            session_length_button(&length, selected, on_select)
                        })}
                </div>
            } else {
                <p class={Typography::BodyMuted.class()}>{"Select supported exercises and a valid session length."}</p>
            }
            {props.draft.has_exercise("spot-mistake").then(|| html! {
                <p
                    class={Typography::BodyMuted.class()}
                    data-spot-mistake-practice-only=""
                >
                    {"Spot the Mistake separates finding the error from repairing it. Example results do not count toward mastery."}
                </p>
            }).unwrap_or_default()}
        </section>
    }
}

fn session_length_button(
    length: &SessionLength,
    selected: bool,
    on_select: Callback<MouseEvent>,
) -> Html {
    let button_classes = classes!(
        "flex",
        "h-12",
        "w-20",
        "items-center",
        "justify-center",
        "rounded-xl",
        "border",
        "font-semibold",
        "transition-colors",
        "motion-reduce:transition-none",
        if selected {
            "border-accent"
        } else {
            "border-line"
        },
        if selected { "bg-raised" } else { "bg-surface" },
        if selected { "text-accent" } else { "text-ink" },
        (!selected).then_some("hover:bg-raised"),
    );
    let (value, name) = match length {
        SessionLength::Endless => ("∞".to_owned(), "Endless session".to_owned()),
        SessionLength::Fixed(count) => (count.to_string(), format!("{count} rounds")),
    };
    html! {
        <Button
            class={button_classes}
            pressed={selected.to_string()}
            label={name.clone()}
            title={name}
            on_click={on_select}
            data={DataAttributes::default().with("data-setup-choice", value)}
        >
            {match length {
                SessionLength::Endless => html! {
                    <Icon
                        data={IconData::LUCIDE_INFINITY}
                        width="29px"
                        height="29px"
                    />
                },
                SessionLength::Fixed(count) => html! { <span class="text-base">{count}</span> },
            }}
        </Button>
    }
}
