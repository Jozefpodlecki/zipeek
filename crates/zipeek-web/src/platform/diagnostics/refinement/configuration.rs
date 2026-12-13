use super::FIELD;
use zipeek_db::refinement::{MIN_REFINEMENT_DEADLINE_SECONDS, MAX_REFINEMENT_DEADLINE_SECONDS};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::input::NumberField;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub endpoint: String,
    pub model: String,
    pub tokens: String,
    pub oninput: Callback<InputEvent>,
    pub deadline: String,
    pub on_deadline: Callback<InputEvent>,
    pub disabled: bool,
}

#[function_component(ConfigurationPanel)]
pub fn configuration_panel(props: &Props) -> Html {
    html! {
                    <section class="grid gap-3 rounded-xl border border-line p-3 sm:grid-cols-3">
                        <div class="min-w-0">
                            <p class="flex items-center gap-2 text-xs text-muted">
                                <Icon data={IconData::LUCIDE_SERVER} width="14" height="14" />
                                {"AI endpoint"}
                            </p>
                            <p class="mt-1 break-all text-sm">{props.endpoint.clone()}</p>
                        </div>
                        <div class="min-w-0">
                            <p class="flex items-center gap-2 text-xs text-muted">
                                <Icon data={IconData::LUCIDE_CPU} width="14" height="14" />
                                {"Model"}
                            </p>
                            <p class="mt-1 break-all text-sm">
                                {if props.model.is_empty() { "Not configured".into() } else { props.model.clone() }}
                            </p>
                        </div>
                        <label class="flex flex-col gap-1 text-sm">
                            <span class="flex items-center gap-2 text-xs text-muted">
                                <Icon data={IconData::LUCIDE_LAYERS} width="14" height="14" />
                                {"Context window (tokens)"}
                            </span>
                            <NumberField
                                min="4096"
                                max="131072"
                                class={FIELD}
                                value={props.tokens.clone()}
                                on_input={props.oninput.clone()}
                                disabled={props.disabled}
                            />
                        </label>
                        <label class="flex flex-col gap-1 text-sm">
                            <span class="text-xs text-muted">{"AI session deadline (seconds)"}</span>
                            <NumberField min={MIN_REFINEMENT_DEADLINE_SECONDS.to_string()} max={MAX_REFINEMENT_DEADLINE_SECONDS.to_string()} class={FIELD} value={props.deadline.clone()} on_input={props.on_deadline.clone()} disabled={props.disabled} />
                            <span class="text-xs text-muted">{"Total time for all AI tool rounds; individual requests may have shorter limits."}</span>
                        </label>
                    </section>
    }
}
