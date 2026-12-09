use std::{cell::Cell, rc::Rc};
use crate::speech::{RecordedAudioStatus, use_speech_service};
use crate::shared::ui::Spinner;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, PartialEq, Eq)]
enum AssetCheck {
    Unchecked,
    Checking,
    Complete(Result<RecordedAudioStatus, String>),
}

#[function_component(RecordedAssets)]
pub fn recorded_assets() -> Html {
    let speech = use_speech_service();
    let status = use_state(|| AssetCheck::Unchecked);
    let live = use_mut_ref(|| Rc::new(Cell::new(true)));
    let pending = use_mut_ref(|| Rc::new(Cell::new(false)));
    {
        let live = live.borrow().clone();
        use_effect_with((), move |_| move || live.set(false));
    }
    let check = {
        let status = status.clone();
        let live = live.borrow().clone();
        let pending = pending.borrow().clone();
        Callback::from(move |_: MouseEvent| {
            if pending.replace(true) {
                return;
            }
            status.set(AssetCheck::Checking);
            let speech = speech.clone();
            let status = status.clone();
            let live = live.clone();
            let pending = pending.clone();
            spawn_local(async move {
                let result = speech.recorded_audio_status().await;
                pending.set(false);
                if live.get() {
                    status.set(AssetCheck::Complete(result));
                }
            });
        })
    };
    html! {
        <div class="space-y-2 rounded-xl border border-line p-4 text-sm">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="font-semibold">{"Recorded audio assets"}</h3>
                <button type="button" data-recorded-audio-check="" onclick={check}
                    disabled={*status == AssetCheck::Checking}
                    title="Check assets" aria-label="Check assets" class="grid size-9 place-items-center rounded-lg border border-line disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_ROTATE_CCW} width="18px" height="18px" />
                </button>
            </div>
            <div data-recorded-audio-status="" aria-live="polite" class="text-muted">
                {match &*status {
                    AssetCheck::Unchecked => html! {<p>{"Not checked. Checking downloads and validates the shared audio archive."}</p>},
                    AssetCheck::Checking => html! {<span role="status" aria-label="Checking audio assets"><Spinner /></span>},
                    AssetCheck::Complete(Ok(info)) => html! {
                        <div class="space-y-1">
                            <p>{format!("Available · {} word recordings · {} syllable recordings", info.words, info.syllables)}</p>
                            <p>{format!("{:.1} MiB · revision {}", info.byte_length as f64 / 1_048_576.0, info.revision)}</p>
                        </div>
                    },
                    AssetCheck::Complete(Err(error)) => html! {<p>{format!("Audio assets unavailable: {error}")}</p>},
                }}
            </div>
            <p class="text-muted">{"Install optional assets in the source checkout with "}<code>{"cargo make audio-install"}</code>{" and rebuild or redeploy."}</p>
        </div>
    }
}

