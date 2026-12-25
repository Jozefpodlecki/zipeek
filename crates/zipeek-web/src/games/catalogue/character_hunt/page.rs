use crate::app::use_query_params;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::{config::HuntConfig, session::HuntSession, vocabulary::*};

#[function_component(CharacterHuntPage)]
pub fn character_hunt_page() -> Html {
    let params = use_query_params();
    let in_playlist = params.contains_key("playlist");
    let config = HuntConfig::from_query(&params);
    let pool = use_hunt_vocabulary(config.vocabulary.clone());

    let candidate_loading_content = {
        match &pool {
            VocabularyLoadState::Empty => html! {
                <p
                    role="alert"
                    class="rounded-xl border border-line bg-surface p-5"
                >
                    {"No eligible Character Hunt words were found. Choose a larger vocabulary source."}
                </p>
            },
            VocabularyLoadState::Ready(candidates) => html! {
                <HuntSession
                    candidates={candidates.clone()}
                    difficulty={config.difficulty}
                    rounds={config.rounds}
                />
            },
            VocabularyLoadState::Failed(error) => html! {
                <p
                    role="alert"
                    class="rounded-xl border border-line bg-surface p-5"
                >
                    {format!("Could not load vocabulary: {error}")}
                </p>
            },
            VocabularyLoadState::Loading => html! {
                <p
                    role="status"
                >
                    {"Loading eligible vocabulary…"}
                </p>
            },
        }
    };
    html! {
        <main
            data-component="character-hunt"
            class="mx-auto flex w-full max-w-6xl min-h-0 flex-col gap-3 py-3"
        >
            <header>
                <h1
                    class="flex items-center gap-2 text-xl font-bold"
                >
                    <Icon
                        data={IconData::LUCIDE_GRID}
                        width="22px"
                        height="22px"
                    />
                    {"Character Hunt"}
                </h1>
                <p
                    class={Typography::BodyMuted.class()}
                >
                    {if in_playlist {
                        "Find words to finish this exercise and continue to the next."
                    } else {
                        "Select two or three characters to find a word."
                    }}
                </p>
            </header>
            {candidate_loading_content}
        </main>
    }
}
