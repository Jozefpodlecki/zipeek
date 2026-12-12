use yew::prelude::*;
use zipeek_application::{preferences::DiscoveryPreferences, speech::PronunciationRequest};
use zipeek_core::Word;

use crate::dictionary::{DictionaryMeaning, LexicalCriteria};
use crate::speech::SpeakingRecorder;

use super::actions::{ActionsProps, SpotlightActions};
use super::discovery_controls::DiscoveryControls;
use super::discovery_media::{DiscoveryMedia, use_discovery_media};
use super::discovery_media_view::{DiscoveryFallback, DiscoveryMediaView};
use super::meaning_navigator::MeaningNavigator;
use super::word_header::WordSpotlightHeader;

#[derive(Properties, PartialEq)]
pub(super) struct DiscoveryCardProps {
    pub word: Word,
    pub meanings: Vec<DictionaryMeaning>,
    pub selected: usize,
    pub on_select: Callback<usize>,
    pub on_copy: Callback<MouseEvent>,
    pub criteria: LexicalCriteria,
    pub preferences: DiscoveryPreferences,
    pub seed: u64,
    pub actions: ActionsProps,
}

#[function_component(DiscoveryCard)]
pub(super) fn discovery_card(props: &DiscoveryCardProps) -> Html {
    let word = &props.word;
    let sense_order = props
        .meanings
        .get(props.selected)
        .map(|meaning| meaning.sense_order);
    let binding = use_discovery_media(
        word,
        sense_order,
        &props.criteria,
        props.preferences,
        props.seed,
    );
    let reveal_override = use_state_eq(|| None::<bool>);
    let revealed = (*reveal_override)
        .unwrap_or(props.preferences.reveal_meaning || props.preferences.reveal_pinyin);
    let recording = use_state_eq(|| false);
    let on_reveal = {
        let reveal = reveal_override.clone();
        Callback::from(move |_: MouseEvent| reveal.set(Some(!revealed)))
    };
    let on_record = {
        let recording = recording.clone();
        Callback::from(move |_: MouseEvent| recording.set(!*recording))
    };
    let mode = binding.media.mode();
    let fallback = binding.media.fallback();
    let reference = binding.media.reference();
    let target = PronunciationRequest::new(
        &word.simplified,
        "zh-CN",
        word.pinyin_numeric
            .as_deref()
            .or(Some(word.pinyin.as_str())),
    );
    let leading = html! {
        <DiscoveryControls
            hanzi={word.simplified.clone()}
            pinyin={word.pinyin.clone()}
            {revealed}
            recording={*recording}
            has_audio={matches!(&binding.media, DiscoveryMedia::Audio(_))}
            {on_reveal}
            {on_record}
            on_copy={props.on_copy.clone()}
        />
    };
    html! {
        <div
            data-component="discovery-card"
            data-discovery-mode={mode}
            class="mx-auto flex w-full max-w-2xl flex-col items-center gap-3 text-center"
        >
            <DiscoveryMediaView
                media={binding.media}
                generation={binding.generation}
                autoplay={props.preferences.autoplay}
                suspended={*recording}
                on_image_status={binding.on_image_status}
            />
            <WordSpotlightHeader
                simplified={word.simplified.clone()}
                traditional={word.traditional.clone()}
                pinyin={word.pinyin.clone()}
                on_copy={props.on_copy.clone()}
                compact=true
                hide_actions=true
                show_pinyin={revealed}
            />
            if revealed {
                <MeaningNavigator
                    meanings={props.meanings.clone()}
                    selected={props.selected}
                    on_select={props.on_select.clone()}
                />
            }
            <SpotlightActions
                daily={false}
                compact=true
                word_id={props.actions.word_id}
                dictionary_link={props.actions.dictionary_link.clone()}
                writing_link={props.actions.writing_link.clone()}
                sentences_link={props.actions.sentences_link.clone()}
                ai_configured={props.actions.ai_configured}
                {leading}
            />
            <DiscoveryFallback reason={fallback} />
            if *recording {
                <SpeakingRecorder {target} {reference} />
            }
        </div>
    }
}
