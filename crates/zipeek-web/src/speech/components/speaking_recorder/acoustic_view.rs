use std::iter::once;
use yew::prelude::*;
use zipeek_application::speech::{AcousticDescription, RecordingNotice, RelativePitch};
use zipeek_browser::local_speech::AcousticMeasurements;
use zipeek_ui::{
    display::{PitchContour, PitchScale},
    input::{CheckState, Checkbox},
    typography::Typography,
};

use zipeek_services::speech::{AcousticComparison, ReferenceMeasurement};
use zipeek_plugin_web::speech::{PreparedAudioLayout, PreparedAudioPlayer};

#[derive(Properties, PartialEq)]
pub(super) struct AcousticViewProps {
    pub comparison: AcousticComparison,
    pub suspended: bool,
}

#[function_component(AcousticView)]
pub(super) fn acoustic_view(props: &AcousticViewProps) -> Html {
    let prefer_relative = use_state(|| true);
    let learner = &props.comparison.learner;
    let reference = props.comparison.reference.as_ref();
    let learner_plot = RecordingPlot::new(learner);
    let reference_plot = match reference {
        Some(ReferenceMeasurement::Ready { measurement, .. }) => {
            Some(RecordingPlot::new(measurement))
        }
        _ => None,
    };
    let relative_available = learner_plot.description.relative_pitch.is_some()
        && reference_plot
            .as_ref()
            .is_none_or(|plot| plot.description.relative_pitch.is_some());
    let relative = *prefer_relative && relative_available;
    let scale = if relative {
        let profiles = once(&learner_plot)
            .chain(reference_plot.iter())
            .filter_map(|plot| plot.description.relative_pitch.as_ref());
        PitchScale::RelativeSemitones {
            half_range: RelativePitch::shared_half_range(profiles),
        }
    } else {
        PitchScale::Hertz
    };
    let extent = match reference {
        Some(ReferenceMeasurement::Ready { measurement, .. }) => {
            learner.duration_ms.max(measurement.duration_ms)
        }
        _ => learner.duration_ms,
    };
    let change_scale = {
        let prefer_relative = prefer_relative.clone();
        Callback::from(move |checked: bool| prefer_relative.set(checked))
    };
    html! {
        <section data-component="recording-acoustic-measurements" class="space-y-3 rounded-xl border border-line p-3 text-left" aria-label="Pitch measurements">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class={Typography::SmallHeading.class()}>{if relative { "Relative pitch (semitones)" } else { "Estimated pitch (Hz)" }}</h3>
                <label class="flex items-center gap-2 text-sm">
                    <Checkbox
                        state={CheckState::from(relative)}
                        disabled={!relative_available}
                        on_change={change_scale}
                    />
                    {"Speaker-relative"}
                </label>
            </div>
            if let (Some(ReferenceMeasurement::Ready { pronunciation, measurement }), Some(plot)) = (reference, reference_plot.as_ref()) {
                <PitchContour label={format!("Reference ({})", pronunciation.source().map(|source| source.as_str()).unwrap_or("unknown"))}
                    points={plot.points(relative)} {scale} duration_ms={measurement.duration_ms} time_extent_ms={extent}
                    actions={html! {
                        <PreparedAudioPlayer
                            pronunciation={pronunciation.clone()}
                            autoplay=false
                            suspended={props.suspended}
                            layout={PreparedAudioLayout::Compact}
                        />
                    }} />
                {recording_notices(&plot.description)}
            }
            <PitchContour
                label="Your recording"
                points={learner_plot.points(relative)}
                {scale}
                duration_ms={learner.duration_ms}
                time_extent_ms={extent}
            />
            {recording_notices(&learner_plot.description)}
            if let Some(ReferenceMeasurement::Unavailable(message)) = reference {
                <p class={Typography::Caption.class()}>{format!("Reference pitch unavailable: {message}")}</p>
            }
            if relative {
                <p class={Typography::Caption.class()}>{"Zero is each recording's own median pitch. The plots show changes relative to that baseline."}</p>
            } else if !relative_available {
                <p class={Typography::Caption.class()}>{"Not enough pitch estimates for a speaker-relative view; showing Hz instead."}</p>
            }
            <p class={Typography::Caption.class()}>{"Pitch estimates are not aligned to syllables. These contours and recording notices do not assess tones or pronunciation accuracy."}</p>
        </section>
    }
}

struct RecordingPlot {
    raw_points: Vec<(u32, Option<f32>)>,
    description: AcousticDescription,
}

impl RecordingPlot {
    fn new(measurement: &AcousticMeasurements) -> Self {
        let raw_points: Vec<_> = measurement
            .pitch
            .iter()
            .map(|frame| (frame.center_ms, frame.frequency_hz))
            .collect();
        let description = AcousticDescription::describe(
            measurement.rms,
            measurement.near_full_scale_fraction,
            &raw_points,
        );
        Self {
            raw_points,
            description,
        }
    }

    fn points(&self, relative: bool) -> Vec<(u32, Option<f32>)> {
        match (relative, self.description.relative_pitch.as_ref()) {
            (true, Some(profile)) => profile.points().to_vec(),
            _ => self.raw_points.clone(),
        }
    }
}

fn recording_notices(description: &AcousticDescription) -> Html {
    html! {
        <div class="space-y-1" data-component="recording-quality-notices">
            <p class={Typography::Caption.class()}>{format!("Pitch estimates: {} of {} frames", description.pitch_estimates, description.frame_count)}</p>
            {for description.notices.iter().map(|notice| {
                let message = match notice {
                    RecordingNotice::LowSignalLevel => "Low overall signal level.",
                    RecordingNotice::NearFullScaleSamples => "Some samples are near full scale. The input may be too loud.",
                    RecordingNotice::NoPitchEstimates => return Html::default(),
                    RecordingNotice::LimitedPitchEstimates => "Only a few pitch estimates are available; the contour may be incomplete.",
                };
                html! {
                    <p class={Typography::Caption.class()}>
                        {message}
                    </p>
                }
            })}
        </div>
    }
}
