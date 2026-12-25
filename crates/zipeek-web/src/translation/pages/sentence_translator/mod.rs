use crate::app::use_query_params;
use crate::practice::GrammarSelection;
use yew::prelude::*;

const SOURCE_LIMIT: usize = 4000;

mod controls;
mod dictionary_target;
mod generation;
mod insights;
mod navigation;
mod requests;
mod results;
mod state;
mod submission;
mod workspace;

use dictionary_target::DictionarySentenceTarget;
use generation::TargetWord;
use workspace::SentenceWorkspace;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SentenceMode {
    Translate,
    Generate,
    Analyse,
}

#[function_component(SentencesPage)]
pub fn sentences_page() -> Html {
    let params = use_query_params();
    let target = TargetWord {
        hanzi: params
            .get("word")
            .filter(|value| value.chars().count() <= 32)
            .cloned()
            .unwrap_or_default(),
        pinyin: params
            .get("pinyin")
            .filter(|value| value.chars().count() <= 128)
            .cloned()
            .unwrap_or_default(),
        meaning: params
            .get("meaning")
            .filter(|value| value.chars().count() <= 1000)
            .cloned()
            .unwrap_or_default(),
    };
    let grammar = params
        .get("grammar")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|id| *id <= i32::MAX as u32)
        .map(|id| GrammarSelection::default().toggle(id))
        .unwrap_or_default();
    let source = params
        .get("source")
        .filter(|value| value.encode_utf16().count() <= SOURCE_LIMIT)
        .cloned()
        .unwrap_or_default();
    let mode = match params.get("mode").map(String::as_str) {
        Some("analyse") => SentenceMode::Analyse,
        Some("generate") => SentenceMode::Generate,
        Some("translate") => SentenceMode::Translate,
        _ if !target.hanzi.is_empty() || !grammar.all() => SentenceMode::Generate,
        _ => SentenceMode::Translate,
    };
    let key = format!(
        "{:?}|{}|{}|{}|{}|{}",
        params.get("mode"),
        target.hanzi,
        target.pinyin,
        target.meaning,
        params
            .get("grammar")
            .map(String::as_str)
            .unwrap_or_default(),
        source
    );
    if params.contains_key("entry_id") || params.contains_key("sense_id") {
        return html! {
            <main
                data-component="sentences-page"
                class="w-full min-w-0"
            >
                <DictionarySentenceTarget
                    key={format!("{:?}|{:?}", params.get("entry_id"), params.get("sense_id"))}
                    entry_id={params.get("entry_id").cloned().unwrap_or_default()}
                    sense_id={params.get("sense_id").cloned()}
                />
            </main>
        };
    }
    html! {
        <main
            data-component="sentences-page"
            class="w-full min-w-0"
        >
            <SentenceWorkspace
                key={key}
                initial_mode={mode}
                initial_target={target}
                initial_grammar={grammar}
                initial_source={source}
            />
        </main>
    }
}
