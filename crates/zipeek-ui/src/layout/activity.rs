use yew::prelude::*;

use super::*;
use crate::attributes::DataAttributes;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivityFrameSize {
    #[default]
    Standard,
    Wide,
}

impl ActivityFrameSize {
    const fn width_class(self) -> &'static str {
        match self {
            Self::Standard => "max-w-3xl",
            Self::Wide => "max-w-4xl",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ActivityFrameProps {
    #[prop_or_default]
    pub heading: Html,

    #[prop_or_default]
    pub stimulus: Html,
    #[prop_or_default]
    pub visual: Option<ActivityVisual>,
    #[prop_or_default]
    pub size: ActivityFrameSize,
    #[prop_or_default]
    pub translucent: bool,
    #[prop_or_default]
    pub embedded: bool,
    #[prop_or_default]
    pub data: DataAttributes,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ActivityFrame)]
pub fn activity_frame(props: &ActivityFrameProps) -> Html {
    let backdrop = props
        .visual
        .as_ref()
        .filter(|visual| visual.placement == VisualPlacement::Backdrop);
    let stimulus = match props
        .visual
        .as_ref()
        .filter(|visual| visual.placement != VisualPlacement::Backdrop)
    {
        Some(visual) => {
            html! {
                <AdaptiveStimulus visual={visual.clone()}>
                    <>
                        {props.stimulus.clone()}
                    </>
                </AdaptiveStimulus>
            }
        }
        None => props.stimulus.clone(),
    };
    props.data.apply(html! {
        <section
            class={classes!(
            "mx-auto", "w-full", "min-w-0", "space-y-4", "rounded-2xl", "border",
            "border-line", "p-4", "sm:p-6",
            if props.embedded { "border-transparent shadow-none bg-transparent" } else { "shadow-sm" },
            if props.translucent { "bg-surface/75 backdrop-blur-md" } else if props.embedded { "" } else { "bg-surface" },
            props.size.width_class(),
            backdrop.is_some().then_some("activity-frame-backdrop"),
        )}
            data-activity-visual={props.visual.as_ref().map(|visual| visual.placement.name())}
        >
            if let Some(visual) = backdrop {
                <div
                    class="activity-backdrop-layer"
                    aria-hidden="true"
                >
                    if let Some(asset) = &visual.asset {
                        <VisualMedia
                            key={asset.url.to_string()}
                            asset={asset.clone()}
                            backdrop=true
                        />
                    }
                </div>
            }
            {props.heading.clone()}
            {stimulus}
            {for props.children.iter()}
        </section>
    })
}
