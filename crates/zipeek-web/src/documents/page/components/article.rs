use std::rc::Rc;

use yew::prelude::*;
use zipeek_docs::DocumentEntry;

use zipeek_docs::{reading_neighbours};
use super::super::model::DocumentToc;
use super::article_header::ArticleHeader;
use super::article_navigation::ArticleNavigation;
use super::docs_landing::DocsLanding;
use super::loaded_article::LoadedArticle;

#[derive(Properties, PartialEq)]
pub struct ArticleProps {
    pub entries: Rc<Vec<DocumentEntry>>,
    pub current: Option<String>,
    pub heading_target: Option<String>,
    pub on_browse: Callback<String>,
    pub on_toc: Callback<DocumentToc>,
}

#[function_component(DocsArticle)]
pub fn docs_article(props: &ArticleProps) -> Html {
    let show_raw = use_state(|| false);
    let toggle_raw = {
        let show_raw = show_raw.clone();
        Callback::from(move |_| show_raw.set(!*show_raw))
    };
    let selected = props
        .current
        .as_deref()
        .and_then(|path| props.entries.iter().find(|entry| entry.path == path));
    let title = selected.map_or("Documentation", |entry| entry.title.as_str());
    let content = match &props.current {
        Some(path) => {
            let (previous, next) = reading_neighbours(&props.entries, path);
            html! {
                <>
                    <LoadedArticle
                        key={path.clone()}
                        path={path.clone()}
                        heading_target={props.heading_target.clone()}
                        show_raw={*show_raw}
                        on_toc={props.on_toc.clone()}
                    />
                    <ArticleNavigation
                        previous={previous.cloned()}
                        next={next.cloned()}
                    />
                </>
            }
        }
        None => html! {
            <DocsLanding
                entries={props.entries.clone()}
                on_browse={props.on_browse.clone()}
            />
        },
    };
    html! {
        <main
            id="main-content"
            tabindex="-1"
            class="min-w-0 px-5 py-8 sm:px-10 lg:px-14"
            data-docs-article=""
        >
            <div class="mx-auto max-w-4xl">
                <ArticleHeader
                    title={title.to_owned()}
                    path={props.current.clone()}
                    show_raw={*show_raw}
                    on_toggle_raw={toggle_raw}
                />
                {content}
            </div>
        </main>
    }
}
