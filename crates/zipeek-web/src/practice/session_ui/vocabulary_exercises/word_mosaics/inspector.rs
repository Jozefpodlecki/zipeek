use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::Word;

use super::super::answer_review::VocabularyMeanings;
use crate::dictionary::PartOfSpeechBadges;
use zipeek_plugin_web::speech::ListenButton;
use zipeek_exercises::word_mosaics::MosaicTile;

#[derive(Properties, PartialEq)]
pub struct MosaicInspectorProps {
    pub entry: Option<MosaicTile>,
    pub word: Option<Word>,
}

#[function_component(MosaicInspector)]
pub fn mosaic_inspector(props: &MosaicInspectorProps) -> Html {
    html! {
        <aside
            class="relative min-w-0 rounded-lg border border-line bg-raised h-40 md:h-auto"
            aria-label="Vocabulary details"
            data-mosaic-inspector=""
        >
            <div
                class="absolute inset-0 overflow-y-auto p-3 text-sm"
                aria-live="polite"
            >
                if let Some(word) = &props.word {
                    <div
                        class="space-y-2"
                        data-mosaic-inspector-word=""
                    >
                        <div class="flex items-start justify-between gap-2">
                            <div class="min-w-0">
                                <div
                                    class="text-xl font-semibold"
                                    lang="zh-Hans"
                                >{&word.simplified}</div>
                                <div
                                    class="text-muted"
                                    lang="zh-Latn-pinyin"
                                >{&word.pinyin}</div>
                            </div>
                            <ListenButton hanzi={word.simplified.clone()}
                                pinyin={Some(AttrValue::from(word.pinyin_numeric.clone().unwrap_or_else(|| word.pinyin.clone())))} compact=true />
                        </div>
                        <PartOfSpeechBadges codes={word.part_of_speech.iter().map(ToString::to_string).collect::<Vec<_>>()} />
                        if let Some(meaning) = &word.english {
                            <VocabularyMeanings meaning={meaning.clone()} />
                        }
                    </div>
                } else if let Some(entry) = props.entry.as_ref().filter(|entry| entry.is_english) {
                    <VocabularyMeanings meaning={entry.label.clone()} />
                } else {
                    <div
                        class="flex h-full items-center justify-center text-muted"
                        aria-hidden="true"
                    >
                        <Icon
                            data={IconData::LUCIDE_INFO}
                            width="28"
                            height="28"
                        />
                    </div>
                }
            </div>
        </aside>
    }
}
