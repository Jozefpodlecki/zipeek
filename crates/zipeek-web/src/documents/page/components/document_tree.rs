use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use zipeek_ui::button::Button;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_docs::DocumentEntry;

use super::super::explorer_state::TopicKey;
use zipeek_docs::*;

use super::document_link::DocumentLink;

#[derive(Properties, PartialEq)]
pub struct DocumentTreeProps {
    pub entries: Rc<Vec<DocumentEntry>>,
    pub current: Option<String>,
    pub expanded_category: Option<String>,
    pub expanded_topics: BTreeSet<TopicKey>,
    pub on_category_toggle: Callback<String>,
    pub on_topic_toggle: Callback<TopicKey>,
}

#[function_component(DocumentTree)]
pub fn document_tree(props: &DocumentTreeProps) -> Html {
    let groups = use_memo(props.entries.clone(), |entries| group_entries(entries));
    html! {
        <nav
            aria-label="Documentation sections"
            class="space-y-1"
        >
            {for ordered_categories(&groups).into_iter().map(|name| html! {
                <DocumentCategory
                    key={name.clone()}
                    name={name.clone()}
                    topics={groups[name].clone()}
                    open={props.expanded_category.as_ref() == Some(name)}
                    current={props.current.clone()}
                    expanded_topics={props.expanded_topics.clone()}
                    on_toggle={props.on_category_toggle.clone()}
                    on_topic_toggle={props.on_topic_toggle.clone()}
                />
            })}
        </nav>
    }
}

#[derive(Properties, PartialEq)]
struct DocumentCategoryProps {
    name: String,
    topics: BTreeMap<String, Vec<DocumentEntry>>,
    open: bool,
    current: Option<String>,
    expanded_topics: BTreeSet<TopicKey>,
    on_toggle: Callback<String>,
    on_topic_toggle: Callback<TopicKey>,
}

#[function_component(DocumentCategory)]
fn document_category(props: &DocumentCategoryProps) -> Html {
    let on_toggle = {
        let name = props.name.clone();
        let callback = props.on_toggle.clone();
        Callback::from(move |_| callback.emit(name.clone()))
    };
    html! {
        <section class="space-y-1">
            <Button
                expanded={props.open.to_string()}
                class="flex w-full items-center justify-between rounded-lg px-2 py-2 text-left text-sm font-semibold hover:bg-raised"
                on_click={on_toggle}
            >
                <span>{&props.name}</span>
                <Icon
                    data={chevron(props.open)}
                    width="16px"
                    height="16px"
                />
            </Button>
            if props.open {
                <div class="ml-3 space-y-2 border-l border-line pl-3">
                    {for ordered_topics(&props.topics).into_iter().map(|(name, entries)| {
                        let topic_key = (props.name.clone(), name.clone());
                        let open = name.is_empty() || props.expanded_topics.contains(&topic_key);
                        html! {
                            <DocumentTopic
                                key={name.clone()}
                                topic_key={topic_key}
                                entries={entries.clone()}
                                current={props.current.clone()}
                                {open}
                                on_toggle={props.on_topic_toggle.clone()}
                            />
                        }
                    })}
                </div>
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct DocumentTopicProps {
    topic_key: TopicKey,
    entries: Vec<DocumentEntry>,
    current: Option<String>,
    open: bool,
    on_toggle: Callback<TopicKey>,
}

#[function_component(DocumentTopic)]
fn document_topic(props: &DocumentTopicProps) -> Html {
    let on_toggle = {
        let key = props.topic_key.clone();
        let callback = props.on_toggle.clone();
        Callback::from(move |_| callback.emit(key.clone()))
    };
    html! {
        <div class="space-y-1">
            if !props.topic_key.1.is_empty() {
                <Button
                    expanded={props.open.to_string()}
                    on_click={on_toggle}
                    class="flex w-full items-center justify-between rounded-md px-2 py-1.5 text-left text-xs font-semibold text-muted hover:bg-raised hover:text-ink"
                >
                    <span>{&props.topic_key.1}</span>
                    <Icon
                        data={chevron(props.open)}
                        width="14px"
                        height="14px"
                    />
                </Button>
            }
            if props.open {
                <div class="space-y-1">
                    {for props.entries.iter().map(|entry| html! {
                        <DocumentLink
                            key={entry.path.clone()}
                            entry={entry.clone()}
                            selected={props.current.as_ref() == Some(&entry.path)}
                        />
                    })}
                </div>
            }
        </div>
    }
}

fn chevron(open: bool) -> IconData {
    if open {
        IconData::LUCIDE_CHEVRON_DOWN
    } else {
        IconData::LUCIDE_CHEVRON_RIGHT
    }
}
