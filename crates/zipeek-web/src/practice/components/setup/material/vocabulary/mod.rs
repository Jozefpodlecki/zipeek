mod categories;
mod collections;
mod preview;
mod words;

use web_sys::MouseEvent;
use yew::{Callback, Html, Properties, classes, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_exercises::practice_draft::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::config::CONFIG_CHOICE_CLASS;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

use crate::settings::HskPreferencesSelector;
use crate::word_sets::UserWordSet;
use categories::CategoryMaterial;
use collections::CollectionMaterial;
pub use preview::MaterialPreview;
use words::IndividualWords;
use zipeek_application::practice::*;

#[derive(Properties, PartialEq)]
pub struct PracticeVocabularyPanelProps {
    pub material: PracticeMaterial,
    pub resolution: Option<Result<MaterialResolution, String>>,
    pub hsk_standard: u8,
    pub review_count: Option<usize>,
    pub personal_sets: Result<Vec<UserWordSet>, String>,
    pub on_change: Callback<VocabularySource>,
    pub on_toggle_hsk_band: Callback<HskBand>,
    pub on_select_hsk_standard: Callback<u8>,
    pub supports_review: bool,
}

#[function_component(PracticeVocabularyPanel)]
pub fn practice_vocabulary_panel(props: &PracticeVocabularyPanelProps) -> Html {
    let material = VocabularyMaterial::from_source(&props.material.vocabulary);
    let change = props.on_change.reform(VocabularySource::Composed);
    let toggle_dictionary = {
        let material = material.clone();
        let change = change.clone();
        let standard = props.hsk_standard;
        Callback::from(move |_: MouseEvent| {
            let mut next = material.clone();
            if next.dictionary.take().is_none() {
                let mut filters = DictionaryFilters::default();
                if standard == 2 {
                    filters.hsk.clear();
                    if let Ok(band) = HskBand::new(2, 1) {
                        filters.hsk.insert(band);
                    }
                }
                next.dictionary = Some(filters);
            } else {
                next.combination = VocabularyCombination::Union;
            }
            change.emit(next);
        })
    };
    let toggle_review = {
        let material = material.clone();
        let change = change.clone();
        Callback::from(move |_: MouseEvent| {
            let mut next = material.clone();
            next.include_recall = !next.include_recall;
            if !next.has_explicit_sources() {
                next.combination = VocabularyCombination::Union;
            }
            change.emit(next);
        })
    };
    let choose_policy = |policy| {
        let material = material.clone();
        change.reform(move |_: MouseEvent| {
            let mut next = material.clone();
            next.combination = policy;
            next
        })
    };
    let reset_dictionary = {
        let filters = material.dictionary.clone().unwrap_or_default();
        props
            .on_change
            .reform(move |_: MouseEvent| VocabularySource::Dictionary(filters.clone()))
    };
    let explicit = material.has_explicit_sources();
    let dictionary = material.dictionary.is_some();
    html! {
        <section
            class={PanelStyle::Surface.class()}
            data-component="practice-vocabulary-source"
            data-practice-step-panel="vocabulary"
        >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="flex items-center gap-2 font-semibold">
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="20px"
                    />
                    {"Vocabulary"}
                </h3>
                <MaterialPreview resolution={props.resolution.clone()} />
            </div>
            <div class="grid gap-4 xl:grid-cols-2 xl:items-start">
                <div class="min-w-0 space-y-2 rounded-xl border border-line p-2 sm:space-y-3 sm:p-4">
                    <Button
                        class="flex w-full items-center gap-3 text-left min-h-11"
                        label="Include dictionary vocabulary"
                        pressed={dictionary.to_string()}
                        on_click={toggle_dictionary}
                        data={DataAttributes::default().with("data-vocabulary-dictionary", "")}
                    >
                        <Icon
                            data={IconData::LUCIDE_SLIDERS_HORIZONTAL}
                            width="19px"
                            class="shrink-0 text-muted"
                        />
                        <span class="flex-1 text-sm font-semibold">
                            {"Dictionary filters"}
                        </span>
                        <Icon
                            data={if dictionary { IconData::LUCIDE_CHECK_SQUARE } else { IconData::LUCIDE_SQUARE }}
                            width="19px"
                        />
                    </Button>
                    if let Some(filters) = &material.dictionary {
                        <div
                            class="space-y-3 border-t border-line pt-3"
                            data-vocabulary-panel="source"
                        >
                            <p class={Typography::SmallHeading.class()}>
                                {"HSK"}
                            </p>
                            <HskPreferencesSelector
                                standard={props.hsk_standard}
                                bands={filters.hsk.clone()}
                                on_standard={props.on_select_hsk_standard.clone()}
                                on_toggle={props.on_toggle_hsk_band.clone()}
                            />
                            <CategoryMaterial
                                material={material.clone()}
                                on_change={change.clone()}
                            />
                            <p class={Typography::Caption.class()}>
                                {"Levels within HSK and categories within Categories are OR; filter groups are AND."}
                            </p>
                        </div>
                    } else { <p class={Typography::Caption.class()}>{"Choose HSK levels and categories to include dictionary words or restrict collections."}</p> }
                </div>
                <div class="min-w-0 space-y-3 rounded-xl border border-line p-2 sm:space-y-4 sm:p-4">
                    <DisclosurePanel
                        class={classes!("min-w-0")}
                        summary_class={classes!("min-h-12", "cursor-pointer", "font-semibold", "text-sm", "focus-visible:outline-2", "focus-visible:outline-accent")}
                        data={DataAttributes::default().with("data-practice-material-section", "collections")}
                        summary={html! {
                        <>
                            <span class="min-w-0 flex-1">
                                {"Vocabulary collections"}
                            </span>
                            <span class={Typography::Caption.class()}>
                                {material.collections.len()}
                            </span>
                        </>
                    }}
                    >
                        <CollectionMaterial
                            material={material.clone()}
                            personal_sets={props.personal_sets.clone()}
                            supports_acquired={props.supports_review}
                            on_change={change.clone()}
                        />
                    </DisclosurePanel>
                    <DisclosurePanel
                        class={classes!("min-w-0", "border-t", "border-line", "pt-2")}
                        summary_class={classes!("min-h-12", "cursor-pointer", "font-semibold", "text-sm", "focus-visible:outline-2", "focus-visible:outline-accent")}
                        data={DataAttributes::default().with("data-practice-material-section", "words")}
                        summary={html! {
                        <>
                            <span class="min-w-0 flex-1">
                                {"Individual words"}
                            </span>
                            <span class={Typography::Caption.class()}>
                                {material.individual_words.len()}
                            </span>
                        </>
                    }}
                    >
                        <IndividualWords
                            material={material.clone()}
                            on_change={change.clone()}
                        />
                    </DisclosurePanel>
                    <div class="border-t border-line pt-2">
                        <Button
                            class="flex w-full min-h-11 items-center gap-3 text-left disabled:opacity-50"
                            label="Include recall vocabulary"
                            pressed={material.include_recall.to_string()}
                            disabled={!material.include_recall && (!props.supports_review || props.review_count.is_none_or(|count| count < 10))}
                            on_click={toggle_review}
                            data={DataAttributes::default().with("data-vocabulary-review", "")}
                        >
                            <Icon
                                data={IconData::LUCIDE_REFRESH_CW}
                                width="19px"
                                class="shrink-0 text-muted"
                            />
                            <span class="min-w-0 flex-1">
                                <span class="block text-sm font-semibold">
                                    {"Recall review"}
                                </span>
                                <span class={Typography::Caption.class()}>
                                    {if !props.supports_review {"Available for Matching and Multiple Choice".to_owned()} else {props.review_count.map(|count| format!("{count} words with unresolved mistakes")).unwrap_or_else(|| "Learning history required".into())}}
                                </span>
                            </span>
                            <Icon
                                data={if material.include_recall {IconData::LUCIDE_CHECK_SQUARE} else {IconData::LUCIDE_SQUARE}}
                                width="19px"
                            />
                        </Button>
                    </div>
                </div>
            </div>
            if dictionary && explicit {
                <div
                    class="space-y-2 rounded-xl border border-line p-3"
                    aria-label="Vocabulary combination"
                >
                    <p class={Typography::SmallHeading.class()}>
                        {"Combine vocabulary"}
                    </p>
                    <div
                        class="grid gap-2 sm:grid-cols-2"
                        role="group"
                        aria-label="Combination policy"
                    >
                        {for [(VocabularyCombination::Union, "Include all sources", "Matching dictionary words plus selected collections and words (OR)."), (VocabularyCombination::FilterCollections, "Filter selected sources", "Only selected collection, individual and recall words that match dictionary filters (AND).")].into_iter().map(|(policy, title, detail)| html! {
                            <Button
                                class={classes!(CONFIG_CHOICE_CLASS, "flex", "items-start", "gap-3", "text-left", "min-h-14")}
                                label={title}
                                pressed={(material.combination == policy).to_string()}
                                on_click={choose_policy(policy)}
                                data={DataAttributes::default().with("data-material-combination", if policy == VocabularyCombination::Union { "union" } else { "filter_collections" })}
                            >
                                <Icon
                                    data={if policy == VocabularyCombination::Union { IconData::LUCIDE_LAYERS } else { IconData::LUCIDE_FILTER }}
                                    width="18px"
                                    class="shrink-0 mt-0.5"
                                />
                                <span class="flex-1">
                                    <span class="block text-sm font-semibold">
                                        {title}
                                    </span>
                                    <span class={Typography::Caption.class()}>
                                        {detail}
                                    </span>
                                </span>
                                if material.combination == policy { <Icon data={IconData::LUCIDE_CHECK} width="16px" /> }
                            </Button>
                        })}
                    </div>
                </div>
            }
            if explicit && dictionary {
                <Button
                    class="inline-flex items-center gap-2 text-sm text-muted hover:text-ink min-h-10"
                    label="Use dictionary only"
                    on_click={reset_dictionary}
                    data={DataAttributes::default().with("data-material-dictionary-only", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_ROTATE_CCW}
                        width="16px"
                    />
                    {"Use dictionary only"}
                </Button>
            }
        </section>
    }
}
