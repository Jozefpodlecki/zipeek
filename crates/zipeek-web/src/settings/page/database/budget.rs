use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::resource_settings::ResourceBudget;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

use super::state::BudgetEdit;

const MEMORY: [u32; 8] = [128, 256, 512, 1024, 1536, 2048, 4096, 8192];
const SPILL: [u32; 8] = [0, 128, 256, 512, 1024, 2048, 4096, 8192];
const THREADS: [u32; 6] = [1, 2, 4, 6, 8, 16];

fn size(value: u32) -> String {
    if value >= 1024 {
        format!("{} GiB", f64::from(value) / 1024.0)
    } else {
        format!("{value} MiB")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Memory,
    Threads,
    Spill,
}

impl Field {
    fn label(self) -> &'static str {
        match self {
            Self::Memory => "Memory limit",
            Self::Threads => "Threads",
            Self::Spill => "Temporary storage",
        }
    }
    fn icon(self) -> IconData {
        match self {
            Self::Memory => IconData::LUCIDE_SERVER,
            Self::Threads => IconData::LUCIDE_CPU,
            Self::Spill => IconData::LUCIDE_HARD_DRIVE,
        }
    }
    fn value(self, budget: ResourceBudget) -> u32 {
        match self {
            Self::Memory => budget.memory_mib,
            Self::Threads => budget.threads,
            Self::Spill => budget.spill_mib,
        }
    }
    fn edit(self, value: u32) -> BudgetEdit {
        match self {
            Self::Memory => BudgetEdit::Memory(value),
            Self::Threads => BudgetEdit::Threads(value),
            Self::Spill => BudgetEdit::Spill(value),
        }
    }
    fn choices(self) -> &'static [u32] {
        match self {
            Self::Memory => &MEMORY,
            Self::Threads => &THREADS,
            Self::Spill => &SPILL,
        }
    }
    fn display(self, value: u32) -> String {
        match self {
            Self::Threads => value.to_string(),
            Self::Spill if value == 0 => "Disabled".into(),
            _ => size(value),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct BudgetProps {
    pub title: AttrValue,
    pub icon: IconData,
    pub budget: ResourceBudget,
    pub startup: ResourceBudget,
    pub maximum: ResourceBudget,
    pub disabled: bool,
    pub on_change: Callback<BudgetEdit>,
}

#[function_component(BudgetCard)]
pub fn budget_card(props: &BudgetProps) -> Html {
    let fields = [Field::Memory, Field::Threads, Field::Spill].into_iter().map(|field| {
        let value = field.value(props.budget);
        let mut options: Vec<u32> = field.choices().iter().copied().filter(|option| *option <= field.value(props.maximum)).collect();
        if !options.contains(&value) {
            options.push(value);
            options.sort_unstable();
        }
        let callback = props.on_change.clone();
        let on_change = Callback::from(move |value: AttrValue| {
            if let Ok(value) = value.parse() {
                callback.emit(field.edit(value));
            }
        });
        let label = format!("{} {}", props.title, field.label());
        html! {
            <div class="flex min-w-0 flex-wrap items-center justify-between gap-2">
                <div class="flex min-w-0 items-center gap-2 text-sm">
                    <Icon
                        data={field.icon()}
                        width="18px"
                        height="18px"
                        class="shrink-0 text-muted"
                    />
                    <span>{field.label()}</span>
                </div>
                <SelectField
                    style={FieldStyle::RaisedSelect}
                    value={value.to_string()}
                    {on_change}
                    {label}
                    disabled={props.disabled}
                    class="max-w-full text-sm"
                    options={options.into_iter().map(|option| SelectOption::new(option, field.display(option))).collect::<Vec<_>>()}
                />
            </div>
        }
    });
    html! {
        <section class="min-w-0 space-y-3 rounded-xl border border-line p-3 sm:p-4">
            <h3 class={classes!(Typography::SmallHeading.class(), "flex", "items-center", "gap-2")}>
                <Icon
                    data={props.icon}
                    width="20px"
                    height="20px"
                />{props.title.clone()}
            </h3>
            {for fields}
            <p class="break-words text-xs text-muted">{format!("Startup budget: {} memory · {} threads · {} spill", size(props.startup.memory_mib), props.startup.threads, size(props.startup.spill_mib))}</p>
        </section>
    }
}
