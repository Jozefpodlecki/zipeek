use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;

use zipeek_docs::*;

use crate::app::Route;

#[derive(Properties, PartialEq)]
pub struct ArticleHeaderProps {
    pub title: String,
    pub path: Option<String>,
    pub show_raw: bool,
    pub on_toggle_raw: Callback<MouseEvent>,
}

#[function_component(ArticleHeader)]
pub fn article_header(props: &ArticleHeaderProps) -> Html {
    let crumbs = props
        .path
        .as_deref()
        .map(|path| [category(path), topic(path)]);
    let breadcrumb = crumbs
        .map(|items| {
            html! {
                <>
                    {for items.into_iter().map(|item| html! {
                        <><span>{"/"}</span><span>{item}</span></>
                    })}
                </>
            }
        })
        .unwrap_or_default();
    let actions = props.path.as_ref().map(|path| {
        let label = if props.show_raw { "Show rendered article" } else { "View Markdown source" };
        let github_url = format!("https://github.com/Jozefpodlecki/zipeek/blob/master/docs/{path}");
        let button_classes = classes!(
            "inline-flex", "h-10", "w-10", "items-center", "justify-center", "rounded-lg",
            "border", "border-line", "bg-raised", "text-ink", "hover:border-accent",
            "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent",
        );
        html! {
            <div class="mb-6 flex flex-wrap items-center justify-between gap-3">
                <p class="font-mono text-xs text-muted break-all">{format!("docs/{path}")}</p>
                <div class="flex items-center gap-2">
                    <IconButton
                        class={button_classes.clone()}
                        title={label}
                        label={label}
                        on_click={props.on_toggle_raw.clone()}
                        data={DataAttributes::default().with("data-docs-source-toggle", "")}
                        icon={IconData::LUCIDE_CODE}
                        width="17px"
                        height="17px"
                    />
                    <a
                        class={button_classes}
                        title="View on GitHub"
                        aria-label="View on GitHub (opens a new tab)"
                        target="_blank"
                        rel="noopener noreferrer"
                        href={github_url}
                    >
                        <Icon
                            data={IconData::LUCIDE_EXTERNAL_LINK}
                            width="17px"
                            height="17px"
                        />
                    </a>
                </div>
            </div>
        }
    }).unwrap_or_default();
    html! {
        <header>
            <nav
                aria-label="Breadcrumb"
                class="mb-5 flex flex-wrap gap-2 text-xs text-muted"
            >
                <Link<Route> to={Route::Docs}>{"Docs"}</Link<Route>>
                {breadcrumb}
            </nav>
            <h1 class="mb-4 text-3xl font-bold sm:text-4xl">{&props.title}</h1>
            {actions}
        </header>
    }
}
