use std::iter::once;
use crate::courses::use_grammar_catalogue;
use std::collections::BTreeMap;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

const PAGE_SIZE: usize = 20;
const CONTROL: &str = "rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";

#[function_component(GrammarCatalogueExplorer)]
pub fn grammar_catalogue_explorer() -> Html {
    let (catalogue, retry) = use_grammar_catalogue();
    let query = use_state(String::new);
    let category = use_state(|| 0u32);
    let page = use_state(|| 0usize);
    let oninput = {
        let (query, page) = (query.clone(), page.clone());
        Callback::from(move |event: InputEvent| {
            query.set(event.target_unchecked_into::<HtmlInputElement>().value());
            page.set(0);
        })
    };
    let onchange = {
        let (category, page) = (category.clone(), page.clone());
        Callback::from(move |value: AttrValue| {
            if let Ok(value) = value.parse() {
                category.set(value);
                page.set(0);
            }
        })
    };
    let refresh = {
        let retry = retry.clone();
        Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1)))
    };
    let previous = {
        let page = page.clone();
        Callback::from(move |_: MouseEvent| page.set(page.saturating_sub(1)))
    };
    let next = {
        let page = page.clone();
        Callback::from(move |_: MouseEvent| page.set(*page + 1))
    };
    html! {
        <section
            class="rounded-xl border border-line bg-surface p-4 space-y-4"
            data-grammar-catalogue=""
        >
            <header class="flex items-center justify-between gap-3">
                <div>
                    <h2 class="font-semibold text-ink">
                        {"Grammar Explorer"}
                    </h2>
                    <p class={Typography::BodyMuted.class()}>
                        {"Browse the installed grammar catalogue, independently of recorded practice."}
                    </p>
                </div>
                <IconButton
                    class={CONTROL}
                    on_click={refresh}
                    label="Refresh grammar catalogue"
                    title="Refresh grammar catalogue"
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="18"
                    height="18"
                />
            </header>
            {match &*catalogue {
                None => html!{
                    <p
                        role="status"
                        class={Typography::BodyMuted.class()}
                    >
                        {"Loading grammar patterns…"}
                    </p>
                },
                Some(Err(error)) => html!{
                    <div
                        role="alert"
                        class="text-sm"
                    >
                        <p>
                            {"Grammar catalogue unavailable. Regenerate and install the dictionary if necessary."}
                        </p>
                        <p class="text-muted">
                            {error}
                        </p>
                    </div>
                },
                Some(Ok(rows)) => {
                    let categories = rows.iter().flat_map(|row| row.categories.iter().map(|category| (category.id, category.name.as_str()))).collect::<BTreeMap<_,_>>();
                    let needle = query.trim().to_lowercase();
                    let matches = rows.iter().filter(|row| (*category == 0 || row.categories.iter().any(|candidate| candidate.id == *category)) && row.matches_query(&needle)).collect::<Vec<_>>();
                    let total = matches.len();
                    let pages = total.div_ceil(PAGE_SIZE).max(1);
                    let current = (*page).min(pages - 1);
                    html!{<>
                        <div class={FlowStyle::WrappingRow.class()}><SearchField class={classes!(CONTROL,"flex-1","min-w-40")} label="Search grammar patterns" placeholder="Search grammar patterns" value={(*query).clone()} on_input={oninput} /><SelectField class={CONTROL} label="Grammar category" value={category.to_string()} on_change={onchange}
                            options={once(SelectOption::new(0, "All categories")).chain(categories.iter().map(|(id,name)| SelectOption::new(id,name))).collect::<Vec<_>>()} /></div>
                        <p
                            class={Typography::Caption.class()}
                            role="status"
                        >
                            {format!("{} of {} grammar patterns",total,rows.len())}
                        </p>
                        if total == 0 {<p class={Typography::BodyMuted.class()}>{"No matching grammar patterns."}</p>}
                        <div class="divide-y divide-line">{for matches.into_iter().skip(current*PAGE_SIZE).take(PAGE_SIZE).map(|row|html!{
                            <details
                                key={row.id.to_string()}
                                class="py-3"
                                data-grammar-pattern={row.id.to_string()}
                            ><summary class="cursor-theme-pointer text-ink"><span class="font-medium">{&row.label}</span><span class="ml-2 text-xs text-muted">{row.topic()}</span></summary><div class="mt-3 space-y-2 pl-4">if !row.notation.is_empty() { <p class={Typography::BodyMuted.class()}>{&row.notation}</p> } <p class="text-sm">{&row.explanation}</p><a href={format!("#/sentences?mode=generate&grammar={}",row.id)} class="inline-flex size-9 items-center justify-center rounded-lg border border-line text-accent hover:bg-raised" aria-label="Generate example sentence" title="Generate example sentence"><Icon data={IconData::LUCIDE_WAND_2} width="17px" /></a></div></details>
                        })}</div>
                        <div class="flex items-center justify-between gap-2">
                            <Button
                                class={CONTROL}
                                on_click={previous}
                                disabled={current==0}
                            >
                                {"Previous"}
                            </Button>
                            <span class={Typography::Caption.class()}>
                                {format!("Page {} of {}",current+1,pages)}
                            </span>
                            <Button
                                class={CONTROL}
                                on_click={next}
                                disabled={current+1>=pages}
                            >
                                {"Next"}
                            </Button>
                        </div>
                    </>}
                }
            }}
        </section>
    }
}
