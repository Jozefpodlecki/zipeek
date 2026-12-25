use super::super::{bindings::*, state::Action};
use super::BankViewProps;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::{attributes::DataAttributes, button::*, input::TextField, layout::CollectionListRow, typography::Typography};

#[function_component(SentenceSetList)]
pub fn sentence_set_list(props: &BankViewProps) -> Html {
    let state = &props.state;
    let command = &props.command;
    let snapshot = state.snapshot.as_ref();
    let busy = state.busy();
    let on_name = {
        let state = props.state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(Action::SetName(input.value()));
        })
    };
    html! {
        <div class="min-w-0 space-y-3">
            <label
                for="sentence-set-name"
                class="text-sm font-semibold"
            >{"New set"}</label>
            <div class="flex gap-2">
                <TextField
                    id="sentence-set-name"
                    value={state.set_name.clone()}
                    on_input={on_name}
                    maxlength="64"
                    disabled={busy}
                    class="min-w-0 flex-1 rounded-lg border border-line bg-raised p-2"
                />
                <Button
                    disabled={busy || state.set_name.trim().is_empty()}
                    on_click={click(command, Command::Create)}
                    variant={ButtonVariant::CompactPrimary}
                    data={DataAttributes::default().with("data-sentence-bank-create", "")}
                >{"Add"}</Button>
            </div>
            if let Some(snapshot) = snapshot {
                if snapshot.sets.is_empty() {
                    <p class={Typography::BodyMuted.class()}>{"Create a set to save sentences."}</p>
                }
                {for snapshot.sets.iter().map(|set| {
                    let active = snapshot.selected.as_ref() == Some(&set.id);
                    html! {
                        <CollectionListRow
                            key={set.id.clone()}
                            title={set.name.clone()}
                            detail={set.members.len().to_string()}
                            icon={IconData::LUCIDE_FOLDER}
                            selected={active}
                            disabled={busy}
                            on_select={click(command, Command::Load(Some(set.id.clone()), 0))}
                            data={DataAttributes::default().with("data-sentence-bank-set", set.id.clone()).with("data-sentence-bank-set-name", set.name.clone())}
                        />
                    }
                })}
            }
        </div>
    }
}
