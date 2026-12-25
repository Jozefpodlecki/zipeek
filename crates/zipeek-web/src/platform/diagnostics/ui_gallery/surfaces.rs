use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::config::*;
use zipeek_ui::display::*;
use zipeek_ui::feedback::ToastSurface;
use zipeek_ui::input::*;
use zipeek_ui::interaction::use_disclosure;
use zipeek_ui::layout::*;
use zipeek_ui::navigation::PageStepper;
use zipeek_ui::progress::*;
use zipeek_ui::typography::Typography;

#[function_component(SurfaceExamples)]
pub fn surface_examples() -> Html {
    let query = use_state(String::new);
    let checked = use_disclosure(true);
    let on_checked = {
        let checked = checked.clone();
        Callback::from(move |value: bool| checked.set(value))
    };
    let page = use_state(|| 0usize);
    let toast = use_state(|| true);
    let on_input = {
        let query = query.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            query.set(input.value());
        })
    };
    let on_previous = {
        let page = page.clone();
        Callback::from(move |_: MouseEvent| page.set((*page).saturating_sub(1)))
    };
    let on_next = {
        let page = page.clone();
        Callback::from(move |_: MouseEvent| page.set((*page + 1).min(4)))
    };
    let on_dismiss = {
        let toast = toast.clone();
        Callback::from(move |_: MouseEvent| toast.set(false))
    };
    let on_show = {
        let toast = toast.clone();
        Callback::from(move |_: MouseEvent| toast.set(true))
    };
    let fraction = (*page + 1) as f64 / 5.0;
    html! {
        <Panel style={PanelStyle::Standard}>
            <SectionHeader
                title="Composed surfaces"
                description="Local search, configuration, paging and notification examples."
            />
            <ResponsiveGrid style={GridStyle::TwoColumns}>
                <ConfigSection label="Search surface">
                    <SearchFrame class="flex items-center gap-2 rounded-lg border border-line p-2" show_icon=true>
                        <SearchField
                            label="Gallery search"
                            value={(*query).clone()}
                            class="min-w-0 flex-1 bg-transparent"
                            {on_input}
                            placeholder="Enter local text"
                        />
                    </SearchFrame>
                    <BadgeGroup label="Example metadata">
                        <Badge>
                            {"Vocabulary"}
                        </Badge>
                        <Badge>
                            {"HSK"}
                        </Badge>
                    </BadgeGroup>
                </ConfigSection>
                <ConfigSection label="Selection surface">
                    <SwitchCard
                        label="Example option"
                        description="Changes local state only."
                        checked={*checked}
                        on_change={on_checked}
                        data={DataAttributes::default().with("data-gallery-switch", "card")}
                    />
                    <div class={FlowStyle::ActionRow.class()}>
                        <PageStepper
                            button_class="grid size-9 place-items-center rounded-lg border border-line disabled:opacity-50"
                            previous_disabled={*page == 0}
                            next_disabled={*page == 4}
                            {on_previous}
                            {on_next}
                        >
                            <span class={Typography::Caption.class()}>
                                {format!("{} / 5", *page + 1)}
                            </span>
                        </PageStepper>
                    </div>
                    <LinearProgress
                        class="h-2 overflow-hidden rounded-full bg-raised"
                        label="Example page progress"
                        value={((*page + 1) * 20).to_string()}
                    >
                        <ScaledProgressFill
                            class="h-full w-full origin-left bg-brand-action transition-transform motion-reduce:transition-none"
                            {fraction}
                        />
                    </LinearProgress>
                </ConfigSection>
            </ResponsiveGrid>
            if *toast {
                <ToastSurface
                    role="status"
                    title="Example notification"
                    message={Some(AttrValue::from("This is not a real notification."))}
                    icon={IconData::LUCIDE_PLUS}
                    icon_class="text-accent"
                    actions={Html::default()}
                    on_mouse_enter={Callback::from(|_: MouseEvent| ())}
                    on_mouse_leave={Callback::from(|_: MouseEvent| ())}
                    on_focus_in={Callback::from(|_: FocusEvent| ())}
                    on_focus_out={Callback::from(|_: FocusEvent| ())}
                    {on_dismiss}
                />
            } else {
                <Button
                    variant={ButtonVariant::CompactOutline}
                    on_click={on_show}
                >
                    {"Restore example notification"}
                </Button>
            }
        </Panel>
    }
}
