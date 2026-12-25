use zipeek_db::refinement::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::input::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub endpoint: String,
    pub model: String,
    pub tokens: Option<u32>,
    pub oninput: Callback<Option<u32>>,
    pub deadline: Option<u32>,
    pub on_deadline: Callback<Option<u32>>,
    pub capabilities: Vec<RefinementCapability>,
    pub on_capability: Callback<(RefinementCapability, bool)>,
    pub disabled: bool,
}

#[function_component(ConfigurationPanel)]
pub fn configuration_panel(props: &Props) -> Html {
    html! {
                    <section class="grid gap-3 rounded-xl border border-line p-3 sm:grid-cols-3">
                        <fieldset class="min-w-0 sm:col-span-3">
                            <legend class="text-xs text-muted">{"Refinement capabilities · next run"}</legend>
                            <div class="mt-1 grid gap-1 sm:grid-cols-2">
                                {for RefinementCapability::ALL.into_iter().map(|capability| {
                                    let available = capability.implemented();
                                    let on_change = props.on_capability.reform(move |enabled| (capability, enabled));
                                    html! {
                                        <label class="flex min-h-12 min-w-0 items-center gap-2 rounded-lg border border-line px-2 py-1 sm:min-h-10">
                                            <Checkbox
                                                state={CheckState::from(props.capabilities.contains(&capability))}
                                                disabled={props.disabled || !available}
                                                label={capability.label()}
                                                {on_change}
                                            />
                                            <span class="min-w-0 text-sm">
                                                {capability.label()}
                                                if !available { <span class="block text-xs text-muted">{"Not implemented"}</span> }
                                                else if capability == RefinementCapability::Difficulty { <span class="block text-xs text-muted">{"ZDF v1 · vocabulary entries and senses"}</span> }
                                            </span>
                                        </label>
                                    }
                                })}
                            </div>
                        </fieldset>
                        <div class="min-w-0">
                            <p class="flex items-center gap-2 text-xs text-muted">
                                <Icon
                                    data={IconData::LUCIDE_SERVER}
                                    width="14"
                                    height="14"
                                />
                                {"AI endpoint"}
                            </p>
                            <p class="mt-1 break-all text-sm">{props.endpoint.clone()}</p>
                        </div>
                        <div class="min-w-0">
                            <p class="flex items-center gap-2 text-xs text-muted">
                                <Icon
                                    data={IconData::LUCIDE_CPU}
                                    width="14"
                                    height="14"
                                />
                                {"Model"}
                            </p>
                            <p class="mt-1 break-all text-sm">
                                {if props.model.is_empty() { "Not configured".into() } else { props.model.clone() }}
                            </p>
                        </div>
                        <label class="flex flex-col gap-1 text-sm">
                            <span class="flex items-center gap-2 text-xs text-muted">
                                <Icon
                                    data={IconData::LUCIDE_LAYERS}
                                    width="14"
                                    height="14"
                                />
                                {"Context window (tokens)"}
                            </span>
                            <NumberField
                                range={IntegerRange::new(4096, 131072, 1)}
                                class="w-full"
                                value={props.tokens.map(u64::from)}
                                update={NumberUpdate::Live(props.oninput.reform(|value: Option<u64>| value.and_then(|value| u32::try_from(value).ok())))}
                                disabled={props.disabled}
                            />
                        </label>
                        <label class="flex flex-col gap-1 text-sm">
                            <span class="text-xs text-muted">{"AI session deadline (seconds)"}</span>
                            <NumberField
                                range={IntegerRange::new(u64::from(MIN_REFINEMENT_DEADLINE_SECONDS), u64::from(MAX_REFINEMENT_DEADLINE_SECONDS), 1)}
                                class="w-full"
                                value={props.deadline.map(u64::from)}
                                update={NumberUpdate::Live(props.on_deadline.reform(|value: Option<u64>| value.and_then(|value| u32::try_from(value).ok())))}
                                disabled={props.disabled}
                            />
                            <span class="text-xs text-muted">{"Total time for all AI tool rounds; individual requests may have shorter limits."}</span>
                        </label>
                    </section>
    }
}
