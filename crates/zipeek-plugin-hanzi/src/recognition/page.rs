use super::controller::use_recognition_controller;
use super::controls::RecognitionControls;
use super::results::RecognitionResults;
use super::workspace::WorkspacePanel;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct RecognizeHanziPageProps {
    pub strokes_available: bool,
}

#[function_component(RecognizeHanziPage)]
pub fn recognize_hanzi_page(props: &RecognizeHanziPageProps) -> Html {
    let controller = use_recognition_controller(props.strokes_available);
    let workspace = controller.workspace();
    let controls = controller.controls();
    let results = controller.results();
    html! {
        <section
            data-component="recognize-hanzi-page"
            class="w-full min-w-0"
        >
            <div
                data-recognition-layout=""
                class="grid min-w-0 items-start gap-3"
            >
                <div class="min-w-0">
                    <WorkspacePanel
                        canvas={workspace.canvas}
                        file_input={workspace.file_input}
                        input={workspace.input}
                        can_undo={workspace.can_undo}
                        busy={workspace.busy}
                        on_undo={workspace.on_undo}
                        on_clear={workspace.on_clear}
                        on_upload={workspace.on_upload}
                    >
                        <RecognitionControls
                            input={controls.input}
                            busy={controls.busy}
                            active_engine={controls.active_engine}
                            model_configured={controls.model_configured}
                            strokes_available={controls.strokes_available}
                            on_strokes={controls.on_strokes}
                            on_ai={controls.on_ai}
                        />
                    </WorkspacePanel>
                </div>
                <RecognitionResults
                    panel_ref={results.panel_ref}
                    hits={results.hits}
                    busy={results.busy}
                    error={results.error}
                    last_engine={results.last_engine}
                />
            </div>
        </section>
    }
}
