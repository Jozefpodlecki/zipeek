use crate::feedback::*;
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualPlacement {
    Left,
    Right,
    Top,
    Backdrop,
}

impl VisualPlacement {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Top, Self::Backdrop];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Backdrop => "backdrop",
        }
    }

    pub fn weighted(seed: u64, allow_side: bool) -> Self {
        let mut value = seed ^ 0x9e37_79b9_7f4a_7c15;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^= value >> 31;
        let candidates: [(Self, u64); 4] = [
            (Self::Backdrop, 40),
            (Self::Left, 25),
            (Self::Right, 25),
            (Self::Top, 10),
        ];
        let eligible = candidates
            .into_iter()
            .filter(|(placement, _)| allow_side || !matches!(placement, Self::Left | Self::Right));
        let mut draw = value % eligible.clone().map(|(_, weight)| weight).sum::<u64>();
        for (placement, weight) in eligible {
            if draw < weight {
                return placement;
            }
            draw -= weight;
        }
        Self::Backdrop
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualAsset {
    pub url: AttrValue,
    pub alt: AttrValue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityVisual {
    pub placement: VisualPlacement,
    pub asset: Option<VisualAsset>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VisualLoad {
    Pending,
    Ready,
    Failed,
}

impl VisualLoad {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct VisualMediaProps {
    pub asset: VisualAsset,
    #[prop_or_default]
    pub backdrop: bool,
    #[prop_or_default]
    pub contain: bool,
    #[prop_or_default]
    pub show_loading: bool,
    #[prop_or_default]
    pub on_status: Callback<VisualLoad>,
}

#[function_component(VisualMedia)]
pub fn visual_media(props: &VisualMediaProps) -> Html {
    let load = use_state_eq(|| VisualLoad::Pending);
    let onload = {
        let load = load.clone();
        let status = props.on_status.clone();
        Callback::from(move |_: Event| {
            load.set(VisualLoad::Ready);
            status.emit(VisualLoad::Ready);
        })
    };
    let onerror = {
        let load = load.clone();
        let status = props.on_status.clone();
        Callback::from(move |_: Event| {
            load.set(VisualLoad::Failed);
            status.emit(VisualLoad::Failed);
        })
    };
    let image_classes = classes!(
        "activity-visual-image",
        props.backdrop.then_some("activity-visual-image-backdrop"),
        props.contain.then_some("activity-visual-image-contain"),
    );
    html! {
        <div
            class="activity-visual-media"
            data-visual-load={(*load).name()}
        >
            if props.show_loading && *load == VisualLoad::Pending {
                <LoadingState
                    label="Loading illustration"
                    size={SpinnerSize::Compact}
                    class="absolute inset-0 grid place-items-center"
                />
            }
            <img
                crossorigin="anonymous"
                src={props.asset.url.clone()}
                alt={props.asset.alt.clone()}
                {onload}
                {onerror}
                draggable="false"
                class={image_classes}
            />
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct AdaptiveStimulusProps {
    pub visual: ActivityVisual,
    pub children: Children,
}

#[function_component(AdaptiveStimulus)]
pub fn adaptive_stimulus(props: &AdaptiveStimulusProps) -> Html {
    html! {
        <div class="activity-stimulus-container">
            <div
                class="activity-stimulus"
                data-stimulus-placement={props.visual.placement.name()}
            >
                <div class="activity-stimulus-image">
                    if let Some(asset) = &props.visual.asset {
                        <VisualMedia
                            key={asset.url.to_string()}
                            asset={asset.clone()}
                        />
                    }
                </div>
                <div class="activity-stimulus-content">{for props.children.iter()}</div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weighted_selection_is_stable_and_excludes_ineligible_sides() {
        for seed in 0..1000 {
            assert_eq!(
                VisualPlacement::weighted(seed, true),
                VisualPlacement::weighted(seed, true)
            );
            assert!(matches!(
                VisualPlacement::weighted(seed, false),
                VisualPlacement::Top | VisualPlacement::Backdrop
            ));
        }
        for placement in VisualPlacement::ALL {
            assert!((0..1000).any(|seed| VisualPlacement::weighted(seed, true) == placement));
        }
    }
}
