use wasm_bindgen::JsCast;
use web_sys::Element;
use yew::prelude::*;
use zipeek_docs::render_document;

use crate::documents::hooks::use_document_service;
use crate::shared::ui::scroller::use_scroller;

#[derive(Properties, PartialEq)]
pub struct MarkdownArticleProps {
    pub path: String,
    pub text: String,
}

#[function_component(MarkdownArticle)]
pub fn markdown_article(props: &MarkdownArticleProps) -> Html {
    let service = use_document_service();
    let scroller = use_scroller();
    let on_article_click = Callback::from(move |event: MouseEvent| {
        let Some(link) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|element| element.closest(r##"a[href^="#"]"##).ok().flatten())
        else {
            return;
        };
        let Some(fragment) = link.get_attribute("href") else {
            return;
        };
        if fragment.len() <= 1 || fragment.starts_with("#/docs/") {
            return;
        }
        if scroller.to_id(&fragment[1..]) {
            event.prevent_default();
        }
    });
    let base = service
        .as_ref()
        .map(|service| service.base_url().to_owned())
        .map_err(ToString::to_string);
    let rendered = use_memo(
        (props.text.clone(), props.path.clone(), base),
        |(text, path, base)| base.clone().map(|base| render_document(text, path, &base)),
    );
    let article_classes = classes!(
        "text-base",
        "leading-7",
        "max-w-none",
        "[&_a]:text-accent",
        "[&_a]:underline",
        "[&_h1]:text-3xl",
        "[&_h2]:text-2xl",
        "[&_h3]:text-xl",
        "[&_p]:my-4",
        "[&_ul]:list-disc",
        "[&_ol]:list-decimal",
        "[&_ul]:pl-6",
        "[&_ol]:pl-6",
        "[&_li]:my-1",
        "[&_pre]:my-4",
        "[&_pre]:overflow-x-auto",
        "[&_pre]:rounded-lg",
        "[&_pre]:bg-raised",
        "[&_pre]:p-4",
        "[&_code]:break-words",
        "[&_pre_code]:break-normal",
        "[&_blockquote]:border-l-4",
        "[&_blockquote]:border-line",
        "[&_blockquote]:pl-4",
        "[&_blockquote]:italic",
        "[&_table]:my-5",
        "[&_table]:w-full",
        "[&_th]:border",
        "[&_td]:border",
        "[&_th]:border-line",
        "[&_td]:border-line",
        "[&_th]:p-2",
        "[&_td]:p-2",
        "[&_th]:text-left",
        "[&_img]:max-w-full",
        "[&_img]:rounded-lg",
    );
    let rendered = match rendered.as_ref() {
        Ok(rendered) => rendered,
        Err(message) => return html! { <p role="alert">{message}</p> },
    };
    html! {
        <article data-docs-markdown="" onclick={on_article_click} class={article_classes}>
            {Html::from_html_unchecked(AttrValue::from(rendered.clone()))}
        </article>
    }
}
