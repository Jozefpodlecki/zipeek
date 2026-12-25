use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::feedback::*;
use zipeek_ui::layout::*;

use zipeek_plugin_web::speech::PreparedAudioPlayer;

use super::discovery_media::DiscoveryMedia;

#[derive(Properties, PartialEq)]
pub(super) struct DiscoveryMediaViewProps {
    pub media: DiscoveryMedia,
    pub generation: Option<u64>,
    pub autoplay: bool,
    pub suspended: bool,
    pub on_image_status: Callback<VisualLoad>,
}

#[function_component(DiscoveryMediaView)]
pub(super) fn discovery_media_view(props: &DiscoveryMediaViewProps) -> Html {
    let content = match &props.media {
        DiscoveryMedia::Preparing => html! {
            <LoadingState
                label="Preparing media"
                size={SpinnerSize::Compact}
            />
        },
        DiscoveryMedia::Text(_) => return Html::default(),
        DiscoveryMedia::Audio(audio) => html! {
            <div class="w-full">
                <PreparedAudioPlayer
                    pronunciation={audio.clone()}
                    autoplay={props.autoplay}
                    suspended={props.suspended}
                />
            </div>
        },
        DiscoveryMedia::Image { url, subject, .. } => {
            let asset = VisualAsset {
                url: url.clone().into(),
                alt: subject.clone().into(),
            };
            let key = format!("{}:{url}", props.generation.unwrap_or_default());
            html! {
                <VisualMedia
                    {key}
                    {asset}
                    contain=true
                    show_loading=true
                    on_status={props.on_image_status.clone()}
                />
            }
        }
    };
    html! {
        <div class="relative flex h-36 w-full items-center justify-center overflow-hidden rounded-xl sm:h-56">
            {content}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct DiscoveryFallbackProps {
    pub reason: Option<&'static str>,
}

#[function_component(DiscoveryFallback)]
pub(super) fn discovery_fallback(props: &DiscoveryFallbackProps) -> Html {
    let Some(reason) = props.reason else {
        return Html::default();
    };
    html! {
        <span
            data-discovery-fallback=""
            class="inline-flex items-center gap-1 text-xs text-muted"
            role="status"
            title={reason}
        >
            <Icon
                data={IconData::LUCIDE_INFO}
                width="13px"
                height="13px"
            />
            {reason}
        </span>
    }
}
