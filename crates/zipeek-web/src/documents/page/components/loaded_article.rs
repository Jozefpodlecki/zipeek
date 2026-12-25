use yew::prelude::*;
use zipeek_docs::document_headings;

use super::super::hooks::*;
use super::super::model::DocumentToc;
use super::markdown_article::MarkdownArticle;
use crate::shared::ui::use_scroller;
use zipeek_services::documents::DocumentError;

#[derive(Properties, PartialEq)]
pub struct LoadedProps {
    pub path: String,
    pub heading_target: Option<String>,
    pub show_raw: bool,
    pub on_toc: Callback<DocumentToc>,
}

#[function_component(LoadedArticle)]
pub fn loaded_article(props: &LoadedProps) -> Html {
    let scroller = use_scroller();
    let state = use_document(props.path.clone());
    let target = props.heading_target.clone();
    let raw = props.show_raw;
    let ready = matches!(&*state, LoadState::Ready(_));
    {
        let on_toc = props.on_toc.clone();
        let path = props.path.clone();
        let content = match &*state {
            LoadState::Ready(text) if !raw => Some(text.clone()),
            _ => None,
        };
        use_effect_with(content, move |content| {
            let headings = content
                .as_ref()
                .map(|text| {
                    document_headings(text)
                        .into_iter()
                        .filter(|heading| heading.level <= 3)
                        .collect()
                })
                .unwrap_or_default();
            on_toc.emit(DocumentToc {
                path: path.clone(),
                headings,
            });
            || ()
        });
    }
    {
        let scroller = scroller.clone();
        use_effect_with((target, ready, raw), move |(target, ready, raw)| {
            if !*raw && *ready {
                if let Some(target) = target {
                    scroller.to_id(target);
                }
            }
            || ()
        });
    }
    match &*state {
        LoadState::Loading => {
            html! {
                <p
                    role="status"
                    class="text-muted"
                >
                    {"Loading document..."}
                </p>
            }
        }
        LoadState::Error(error) => {
            log::warn!("Documentation article: {error}");
            let message = match error {
                DocumentError::NotFound(_) => "Document not found.",
                DocumentError::InvalidPath(_) => "Select a valid Markdown document.",
                _ => "Document could not be loaded.",
            };
            html! {
                <p
                    role="alert"
                    class="rounded-lg border border-line p-4"
                >
                    {message}
                </p>
            }
        }
        LoadState::Ready(text) if props.show_raw => html! {
            <pre
                data-docs-source=""
                class="whitespace-pre-wrap break-words overflow-x-auto rounded-xl border border-line bg-raised p-5 font-mono text-sm"
            >
                {text}
            </pre>
        },
        LoadState::Ready(text) => html! {
            <MarkdownArticle
                path={props.path.clone()}
                text={text.clone()}
            />
        },
    }
}
