use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::{preferences::DiscoveryPreferences, speech::PronunciationRequest};
use zipeek_core::Word;
use zipeek_services::image_generation::forget_vocabulary_image;
use zipeek_ui::{attributes::DataAttributes, button::{ButtonVariant, IconButton}, feedback::{LoadingState, SpinnerSize}, layout::{VisualAsset, VisualLoad, VisualMedia}};

use crate::{dictionary::{DictionaryMeaning, LexicalCriteria}, platform::{browser::use_browser_window, service_hooks::use_native_image}, speech::{ListenButton, PreparedAudioPlayer, SpeakingRecorder}};
use super::{actions::{ActionsProps, SpotlightActions}, discovery_media::{DiscoveryMedia, use_discovery_media}, meaning_navigator::MeaningNavigator, word_header::WordSpotlightHeader};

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
    let media = use_discovery_media(word, props.meanings.get(props.selected).map(|meaning| meaning.sense_order), &props.criteria, props.preferences, props.seed);
    let image_service = use_native_image();
    let browser = use_browser_window();
    let reveal_override = use_state_eq(|| None::<bool>);
    let revealed = (*reveal_override).unwrap_or(props.preferences.reveal_meaning || props.preferences.reveal_pinyin);
    let recording = use_state_eq(|| false);
    let failed_url = use_state_eq(|| None::<String>);
    let on_reveal = { let reveal = reveal_override.clone(); Callback::from(move |_: MouseEvent| reveal.set(Some(!revealed))) };
    let on_record = { let recording = recording.clone(); Callback::from(move |_: MouseEvent| recording.set(!*recording)) };
    let media_view = match &media {
        DiscoveryMedia::Preparing => html! { <LoadingState label="Preparing media" size={SpinnerSize::Compact} /> },
        DiscoveryMedia::Text(_) => Html::default(),
        DiscoveryMedia::Audio(audio) => html! { <div class="w-full"><PreparedAudioPlayer pronunciation={audio.clone()} autoplay={props.preferences.autoplay} suspended={*recording} /></div> },
        DiscoveryMedia::Image { request, endpoint, url, subject } if failed_url.as_ref() != Some(url) => {
            let on_status = {
                let (request, endpoint, url) = (request.clone(), endpoint.clone(), url.clone());
                let failed_url = failed_url.clone();
                Callback::from(move |status| {
                    if status == VisualLoad::Failed {
                        forget_vocabulary_image(&image_service, &endpoint, &request, &url);
                        failed_url.set(Some(url.clone()));
                    }
                })
            };
            html! { <VisualMedia key={url.clone()} asset={VisualAsset { url: url.clone().into(), alt: subject.clone().into() }} contain=true show_loading=true {on_status} /> }
        }
        DiscoveryMedia::Image { .. } => Html::default(),
    };
    let show_media = match &media {
        DiscoveryMedia::Text(_) => false,
        DiscoveryMedia::Image { url, .. } => failed_url.as_ref() != Some(url),
        _ => true,
    };
    let mode = match &media {
        DiscoveryMedia::Preparing => "preparing",
        DiscoveryMedia::Text(_) => "text",
        DiscoveryMedia::Image { url, .. } if failed_url.as_ref() != Some(url) => "image",
        DiscoveryMedia::Image { .. } => "text",
        DiscoveryMedia::Audio(_) => "audio",
    };
    let fallback = match &media {
        DiscoveryMedia::Text(Some(reason)) => Some(reason.description()),
        DiscoveryMedia::Image { url, .. } if failed_url.as_ref() == Some(url) => Some("The illustration could not be displayed."),
        _ => None,
    };
    let leading = html! {
        <>
            <IconButton variant={ButtonVariant::CompactIconOutline} icon={if revealed { IconData::LUCIDE_EYE_OFF } else { IconData::LUCIDE_EYE }} label={if revealed { "Hide Pinyin and meaning" } else { "Reveal Pinyin and meaning" }} title={if revealed { "Hide Pinyin and meaning" } else { "Reveal Pinyin and meaning" }} pressed={revealed.to_string()} on_click={on_reveal} data={DataAttributes::default().with("data-discover-reveal", "")} />
            if !matches!(&media, DiscoveryMedia::Audio(_)) && !*recording {
                <ListenButton hanzi={word.simplified.clone()} pinyin={Some(AttrValue::from(word.pinyin.clone()))} compact=true outlined=true />
            }
            if browser.is_secure_context() && browser.navigator().media_devices().is_ok() {
                <IconButton variant={ButtonVariant::CompactIconOutline} icon={IconData::LUCIDE_MIC} label="Try pronunciation" title="Try pronunciation" expanded={(*recording).to_string()} on_click={on_record} data={DataAttributes::default().with("data-discover-pronunciation", "")} />
            }
            <IconButton variant={ButtonVariant::CompactIconOutline} icon={IconData::LUCIDE_COPY} label="Copy Chinese characters" title="Copy Chinese characters" on_click={props.on_copy.clone()} data={DataAttributes::default().with("data-copy-hanzi", "").with("data-action", "copy-spotlight-hanzi")} />
        </>
    };
    html! {
        <div data-component="discovery-card" data-discovery-mode={mode} class="mx-auto flex w-full max-w-2xl flex-col items-center gap-3 text-center">
            if show_media {
                <div class="relative flex h-36 w-full items-center justify-center overflow-hidden rounded-xl sm:h-56">{media_view}</div>
            }
            <WordSpotlightHeader simplified={word.simplified.clone()} traditional={word.traditional.clone()} pinyin={word.pinyin.clone()} on_copy={props.on_copy.clone()} compact=true hide_actions=true show_pinyin={revealed} />
            if revealed {
                <MeaningNavigator meanings={props.meanings.clone()} selected={props.selected} on_select={props.on_select.clone()} />
            }
            <SpotlightActions daily={false} compact=true word_id={props.actions.word_id}
                dictionary_link={props.actions.dictionary_link.clone()} writing_link={props.actions.writing_link.clone()}
                sentences_link={props.actions.sentences_link.clone()} ai_configured={props.actions.ai_configured} {leading} />
            if let Some(reason) = fallback {
                <span data-discovery-fallback="" class="inline-flex items-center gap-1 text-xs text-muted" role="status" title={reason}>
                    <Icon data={IconData::LUCIDE_INFO} width="13px" height="13px" />
                    {reason}
                </span>
            }
            if *recording {
                <SpeakingRecorder
                    target={PronunciationRequest::new(&word.simplified, "zh-CN", word.pinyin_numeric.as_deref().or(Some(word.pinyin.as_str())))}
                    reference={match &media { DiscoveryMedia::Audio(audio) => Some(audio.clone()), _ => None }}
                />
            }
        </div>
    }
}
