mod loader;
mod progress;
mod prompt;
mod workspace;

use workspace::WriteHanziExercise;

use yew::prelude::*;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_plugin_web::practice::ExerciseRenderRequest;

pub fn render(request: &ExerciseRenderRequest<'_>) -> Html {
    let ExerciseConfiguration::WriteHanzi(options) = request.configuration else {
        return html! {
            <p role="alert">
                {"Write Hanzi configuration is missing or invalid."}
            </p>
        };
    };
    html! {
        <WriteHanziExercise
            key={request.step_id.to_owned()}
            options={*options}
            vocabulary={request.vocabulary.clone()}
            seed={request.seed}
            session_seed={request.session_seed}
            ordinal={request.configuration_ordinal}
            on_completed={request.on_assessed.clone()}
            on_ready_change={request.on_ready_change.clone()}
        />
    }
}
