use yew::prelude::*;
use zipeek_core::material::SentenceOrigin;
use zipeek_ui::button::*;
use zipeek_ui::layout::CollectionWorkspace;
use zipeek_ui::typography::Typography;

use super::bindings::*;
use super::state::*;
use super::views::*;

#[function_component(SentenceSetsPage)]
pub fn sentence_sets_page() -> Html {
    html! { <SentenceBankWorkspace origin={SentenceOrigin::Manual} /> }
}

#[derive(Properties, PartialEq)]
pub struct WorkspaceProps {
    pub origin: SentenceOrigin,
    #[prop_or_default]
    pub initial_text: String,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub on_saved: Callback<String>,
}

#[function_component(SentenceBankWorkspace)]
pub fn sentence_bank_workspace(props: &WorkspaceProps) -> Html {
    let initial_text = props.initial_text.clone();
    let state = use_reducer_eq(move || BankState {
        forms: vec![FormDraft { text: initial_text, ..FormDraft::default() }],
        ..BankState::default()
    });
    let command = use_bank_commands(state.clone(), props.origin, props.on_saved.clone());
    let snapshot = state.snapshot.as_ref();
    let selected = snapshot.and_then(|snapshot| snapshot.selected_set());
    let refresh = click(
        &command,
        Command::Load(
            snapshot.and_then(|snapshot| snapshot.selected.clone()),
            snapshot.map_or(0, |snapshot| snapshot.offset),
        ),
    );
    let busy = state.busy();
    let sidebar = html! {
        <SentenceSetList
            state={state.clone()}
            command={command.clone()}
        />
    };
    let content = html! {
        <div class="min-w-0 space-y-4">
            if selected.is_some() {
                <SentenceEditor
                    state={state.clone()}
                    command={command.clone()}
                />
                if !props.compact {
                    <SavedSentences
                        state={state.clone()}
                        command={command.clone()}
                    />
                }
            }
            if let Some(operation) = state.operation {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{match operation {
                    Operation::Loading => "Loading sentences…",
                    Operation::Creating => "Creating set…",
                    Operation::Assessing => "Analysing sentence…",
                    Operation::Saving => "Saving sentence…",
                }}</p>
            } else if state.load_error {
                <p class={Typography::BodyMuted.class()}>{"Unable to load Sentence Sets. Refresh to try again."}</p>
            }
        </div>
    };
    html! {
        <section
            data-component="sentence-sets"
            class="space-y-4"
        >
            <div class="flex flex-wrap items-center justify-between gap-2">
                if !props.compact {
                    <h2 class={Typography::SectionTitle.class()}>{"Sentence Sets"}</h2>
                }
                <Button
                    disabled={busy}
                    on_click={refresh}
                    variant={ButtonVariant::CompactOutline}
                >{"Refresh"}</Button>
            </div>
            if props.compact {
                <div class="space-y-4">
                    <aside class="min-w-0 rounded-xl border border-line bg-surface p-3">{sidebar}</aside>
                    {content}
                </div>
            } else {
                <CollectionWorkspace
                    {sidebar}
                    {content}
                />
            }
        </section>
    }
}
