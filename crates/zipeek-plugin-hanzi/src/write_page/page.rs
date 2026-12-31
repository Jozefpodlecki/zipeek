use web_sys::HtmlElement;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_plugin_web::presentation::InlineError;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use super::controller::use_writing_vocabulary;
use super::results::VocabularyResults;
use super::source_controls::VocabularySourceControls;
use super::state::DirectWordState;
use super::workspace::WritingWorkspace;

#[derive(Properties, PartialEq)]
struct WriteHanziRouteStatusProps {
    message: String,
}

#[function_component(WriteHanziRouteStatus)]
fn write_hanzi_route_status(props: &WriteHanziRouteStatusProps) -> Html {
    if props.message.is_empty() {
        return Html::default();
    }
    html! {
        <p
            role="status"
            data-component="write-hanzi-route-status"
            data-write-hanzi-deeplink-status=""
            class={Typography::Caption.class()}
        >
            {props.message.clone()}
        </p>
    }
}

#[function_component(WriteHanziPage)]
pub fn write_hanzi_page() -> Html {
    let vocabulary = use_writing_vocabulary();
    let vocabulary_open = vocabulary.picker_open();
    let picker_toggle = use_node_ref();
    let previous_open = use_mut_ref(|| vocabulary_open);
    {
        let picker_toggle = picker_toggle.clone();
        use_effect_with(vocabulary_open, move |open| {
            if previous_open.replace(*open) && !*open {
                if let Some(button) = picker_toggle.cast::<HtmlElement>() {
                    if button.get_bounding_client_rect().width() > 0.0 {
                        let _ = button.focus();
                    }
                }
            }
        });
    }
    let toggle_vocabulary = vocabulary.toggle_picker();
    let direct_word_status = html! {
        <>
            <WriteHanziRouteStatus message={vocabulary.direct().message()} />
            if let DirectWordState::Failed(error) = vocabulary.direct() {
                <InlineError
                    message="Could not load selected word"
                    code="DICTIONARY_WORD"
                    details={error.clone()}
                />
            }
        </>
    };
    let word = vocabulary.chosen().cloned();
    let character_index = vocabulary.character_index();
    let select_character = vocabulary.select_character();
    let status = vocabulary.status();
    let (source, results) = vocabulary.into_picker();
    html! {
        <section
            data-component="write-hanzi-page"
            data-vocabulary-open={vocabulary_open.to_string()}
            data-state={status}
            class="flex w-full min-w-0 flex-col gap-3"
        >
            <div
                data-studio-writing-layout=""
                class="grid min-w-0 items-start gap-3"
            >
                <section
                    class="min-h-0 min-w-0 rounded-2xl border border-line bg-surface p-3 flex flex-col gap-3"
                    aria-label="Choose vocabulary for writing"
                    data-component="write-hanzi-vocabulary-source"
                >
                    if let Some(word) = &word {
                        <div class="studio-picker-heading flex min-w-0 items-center justify-end gap-2">
                            if !vocabulary_open {
                                <h2 class="mr-auto min-w-0 break-words text-base font-semibold">
                                    <span
                                        class="studio-word-summary"
                                        lang="zh-Hans"
                                    >{word.simplified.clone()}</span>
                                </h2>
                            }
                            <IconButton
                                node_ref={picker_toggle}
                                class="studio-word-toggle"
                                variant={ButtonVariant::RaisedIcon}
                                icon={if vocabulary_open { IconData::LUCIDE_CHEVRON_UP } else { IconData::LUCIDE_SEARCH }}
                                label={if vocabulary_open { "Hide word picker" } else { "Choose another word" }}
                                title={if vocabulary_open { "Hide word picker" } else { "Choose another word" }}
                                expanded={vocabulary_open.to_string()}
                                controls="studio-word-picker"
                                on_click={toggle_vocabulary}
                            />
                        </div>
                    }
                    {direct_word_status}
                    <div
                        id="studio-word-picker"
                        class="flex min-h-0 min-w-0 flex-col gap-3"
                    >
                        <VocabularySourceControls
                            mode={source.mode}
                            selected_set={source.selected_set}
                            query={source.query}
                            submitted={source.submitted}
                            loading={source.loading}
                            available_sets={source.available_sets}
                            on_switch_mode={source.on_switch_mode}
                            on_set_change={source.on_set_change}
                            on_query_input={source.on_query_input}
                            on_keydown={source.on_keydown}
                            on_focus={source.on_focus}
                            on_refresh={source.on_refresh}
                            active_word_id={source.active_word_id}
                        />
                        <VocabularyResults
                            results={results.results}
                            mode={results.mode}
                            submitted={results.submitted}
                            query={results.query}
                            selected={results.selected}
                            expanded={results.expanded}
                            highlighted={results.highlighted}
                            page={results.page}
                            on_page={results.on_page}
                            on_select={results.on_select}
                            on_open={results.on_open}
                            on_retry={results.on_retry}
                            has_more={results.has_more}
                            loading={results.loading}
                            stale={results.stale}
                            search_error={results.search_error}
                        />
                    </div>
                </section>
                <WritingWorkspace
                    {word}
                    {character_index}
                    on_character={select_character}
                />
            </div>
        </section>
    }
}
