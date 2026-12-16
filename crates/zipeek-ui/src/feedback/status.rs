use crate::typography::Typography;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Information,
    Success,
    Warning,
    Error,
}

impl StatusKind {
    fn icon(self) -> IconData {
        match self {
            Self::Information => IconData::LUCIDE_INFO,
            Self::Success => IconData::LUCIDE_CHECK,
            Self::Warning | Self::Error => IconData::LUCIDE_ALERT_TRIANGLE,
        }
    }
    fn role(self) -> &'static str {
        if matches!(self, Self::Warning | Self::Error) {
            "alert"
        } else {
            "status"
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct StatusNoticeProps {
    pub kind: StatusKind,
    #[prop_or_default]
    pub title: AttrValue,
    pub message: AttrValue,
}

#[function_component(StatusNotice)]
pub fn status_notice(props: &StatusNoticeProps) -> Html {
    html! {
        <div
            role={props.kind.role()}
            class="flex min-w-0 items-start gap-2 rounded-lg border border-line bg-raised p-3 text-ink"
        >
            <span class="mt-0.5 shrink-0"><Icon data={props.kind.icon()} width="16px" height="16px"/></span>
            <div class="min-w-0 space-y-1">
                if !props.title.is_empty() { <p class={Typography::SmallHeading.class()}>{props.title.clone()}</p> }
                <p class="break-words text-sm text-muted">{props.message.clone()}</p>
            </div>
        </div>
    }
}
