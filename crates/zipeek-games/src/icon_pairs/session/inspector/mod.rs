use std::rc::Rc;
use zipeek_ui::button::IconButton;

use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::super::contracts::AudioCommand;
use super::super::round::*;
use super::super::state::RunHistory;

mod history;

use history::{HistoryPanel, HistoryQuery, outcome_icon};

#[derive(Properties, PartialEq)]
pub struct InspectorProps {
    pub candidate: Option<Candidate>,
    pub previous_history: RunHistory,
    pub round: Round,
    pub on_audio: Callback<AudioCommand>,
    pub disabled: bool,
}

fn meanings(text: &str) -> Vec<&str> {
    let mut depth = 0usize;
    let mut start = 0;
    let mut result = Vec::new();
    for (index, ch) in text.char_indices() {
        match ch {
            '(' | '[' | '（' => depth += 1,
            ')' | ']' | '）' => depth = depth.saturating_sub(1),
            ';' | '；' | '|' if depth == 0 => {
                result.push(text[start..index].trim());
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    result.push(text[start..].trim());
    result.retain(|value| !value.is_empty());
    result
}

#[derive(Clone, PartialEq)]
enum InspectorView {
    Vocabulary(HistoryQuery),
    History(HistoryQuery),
    Reviewed {
        entry: HistoryEntry,
        inspected: Option<Candidate>,
        query: HistoryQuery,
    },
}

impl Default for InspectorView {
    fn default() -> Self {
        Self::Vocabulary(HistoryQuery::default())
    }
}

impl InspectorView {
    fn query(&self) -> HistoryQuery {
        match self {
            Self::Vocabulary(query) | Self::History(query) | Self::Reviewed { query, .. } => *query,
        }
    }
}

enum InspectorAction {
    OpenVocabulary,
    OpenHistory,
    ChangeQuery(HistoryQuery),
    Review {
        entry: HistoryEntry,
        inspected: Option<Candidate>,
    },
    CandidateChanged(Option<Candidate>),
}

impl Reducible for InspectorView {
    type Action = InspectorAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let query = self.query();
        let next = match action {
            InspectorAction::OpenVocabulary => Self::Vocabulary(query),
            InspectorAction::OpenHistory => Self::History(query),
            InspectorAction::ChangeQuery(query) if matches!(&*self, Self::History(_)) => {
                Self::History(query)
            }
            InspectorAction::Review { entry, inspected } if matches!(&*self, Self::History(_)) => {
                Self::Reviewed {
                    entry,
                    inspected,
                    query,
                }
            }
            InspectorAction::CandidateChanged(candidate) => match &*self {
                Self::Reviewed { inspected, .. } if inspected != &candidate => {
                    Self::Vocabulary(query)
                }
                _ => return self,
            },
            _ => return self,
        };
        if next == *self { self } else { Rc::new(next) }
    }
}

#[function_component(Inspector)]
pub fn inspector(props: &InspectorProps) -> Html {
    let view = use_reducer_eq(InspectorView::default);
    let reviewed = match &*view {
        InspectorView::Reviewed {
            entry, inspected, ..
        } if inspected == &props.candidate => Some(entry),
        _ => None,
    };
    let candidate = reviewed
        .map(|entry| &entry.candidate)
        .or(props.candidate.as_ref());
    let show_history = matches!(&*view, InspectorView::History(_));
    {
        let view = view.clone();
        use_effect_with(props.candidate.clone(), move |candidate| {
            view.dispatch(InspectorAction::CandidateChanged(candidate.clone()));
        });
    }
    let on_history_query = {
        let view = view.clone();
        Callback::from(move |query| view.dispatch(InspectorAction::ChangeQuery(query)))
    };
    let on_review = {
        let view = view.clone();
        let inspected = props.candidate.clone();
        Callback::from(move |entry| {
            view.dispatch(InspectorAction::Review {
                entry,
                inspected: inspected.clone(),
            });
        })
    };
    let content = if show_history {
        Html::default()
    } else if let Some(candidate) = candidate {
        let word = candidate.association;
        let reading = candidate.reading.clone();
        let audio = props.on_audio.clone();
        let onclick = Callback::from(move |_: MouseEvent| {
            audio.emit(AudioCommand::Play {
                hanzi: word.hanzi.to_owned(),
                reading: reading.clone(),
            });
        });
        let meaning = candidate
            .dictionary
            .as_ref()
            .and_then(|word| word.english.as_deref())
            .filter(|meaning| !meaning.trim().is_empty())
            .unwrap_or(word.gloss);
        html! {
            <div
                class="space-y-3"
                data-icon-pairs-inspected={word.hanzi}
            >
                <div class="flex items-center gap-2">
                    <span
                        class="min-w-0 flex-1 break-words text-2xl font-semibold"
                        lang="zh-Hans"
                    >{word.hanzi}</span>
                    <IconButton
                        label="Play pronunciation"
                        title="Play pronunciation"
                        class="grid size-9 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                        disabled={props.disabled}
                        on_click={onclick}
                        icon={IconData::LUCIDE_VOLUME_2}
                        width="20px"
                        height="20px"
                    />
                </div>
                <div
                    class="text-sm text-muted"
                    lang="zh-Latn-pinyin"
                >{&candidate.reading}</div>
                if let Some(entry) = &candidate.dictionary {
                    <div class="flex flex-wrap gap-1">
                        {for entry.part_of_speech.iter().map(|part| html! {
                            <span class="rounded border border-line px-1.5 py-0.5 text-xs capitalize text-muted">{part.as_str().replace('_', " ")}</span>
                        })}
                    </div>
                }
                <ul
                    class="list-disc space-y-1 break-words pl-4 text-sm"
                    lang="en"
                >
                    {for meanings(meaning).into_iter().map(|meaning| html! {
                        <li>
                            {meaning}
                        </li>
                    })}
                </ul>
                if let Some(entry) = reviewed {
                    <div
                        class="flex items-center gap-2 border-t border-line pt-2 text-sm text-muted"
                        data-icon-pairs-reviewed-outcome={entry.outcome.label()}
                    >
                        <Icon
                            data={outcome_icon(entry.outcome)}
                            width="18px"
                            height="18px"
                        />
                        <span>{format!("{} · {} mistakes", entry.outcome.label(), entry.mistakes)}</span>
                    </div>
                }
            </div>
        }
    } else {
        html! {
            <div
                class="grid h-full place-items-center text-muted"
                aria-label="Match a pair to review its vocabulary"
            >
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="32px"
                    height="32px"
                />
            </div>
        }
    };
    let tabs = [
        (false, "Vocabulary", IconData::LUCIDE_BOOK_OPEN),
        (true, "Run history", IconData::LUCIDE_HISTORY),
    ];
    html! {
        <aside
            data-icon-pairs-inspector=""
            aria-label="Vocabulary inspector"
            class="h-48 min-w-0 overflow-y-auto rounded-xl border border-line bg-surface p-3 lg:h-full lg:max-h-[28rem]"
        >
            <div class="mb-3 flex gap-2 border-b border-line pb-2">
                {for tabs.into_iter().map(|(history, label, icon)| {
                    let view = view.clone();
                    let selected = show_history == history;
                    let class = classes!(
                        "grid",
                        "size-11",
                        "shrink-0",
                        "place-items-center",
                        "rounded-lg",
                        "border",
                        "focus-visible:outline-2",
                        "focus-visible:outline-accent",
                        if selected {
                            classes!("border-accent", "bg-accent-soft")
                        } else {
                            classes!("border-line", "hover:bg-raised")
                        },
                    );
                    let onclick = Callback::from(move |_: MouseEvent| {
                        let action = if history {
                            InspectorAction::OpenHistory
                        } else {
                            InspectorAction::OpenVocabulary
                        };
                        view.dispatch(action);
                    });
                    html! {
                        <IconButton
                            class={class}
                            label={label}
                            title={label}
                            pressed={selected.to_string()}
                            on_click={onclick}
                            icon={icon}
                            width="20px"
                            height="20px"
                        />
                    }
                })}
            </div>
            if let InspectorView::History(query) = &*view {
                <HistoryPanel
                    query={*query}
                    current={props.round.history()}
                    previous={props.previous_history.clone()}
                    on_change={on_history_query}
                    {on_review}
                />
            } else {
                {content}
            }
        </aside>
    }
}

#[cfg(test)]
mod tests;
