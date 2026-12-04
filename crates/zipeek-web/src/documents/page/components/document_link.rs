use yew::prelude::*;
use yew_router::prelude::*;
use zipeek_docs::DocumentEntry;

use super::super::navigation::doc_route;
use crate::app::Route;

#[derive(Properties, PartialEq)]
pub struct DocumentLinkProps {
    pub entry: DocumentEntry,
    pub selected: bool,
}

#[function_component(DocumentLink)]
pub fn document_link(props: &DocumentLinkProps) -> Html {
    let link_classes = classes!(
        "block",
        "rounded-md",
        "px-2",
        "py-1.5",
        "text-sm",
        "break-words",
        "hover:bg-raised",
        if props.selected {
            "bg-raised font-semibold text-accent"
        } else {
            "text-ink"
        },
    );
    html! {
        <Link<Route>
            to={doc_route(&props.entry.path)}
            classes={link_classes}
        >
            {&props.entry.title}
        </Link<Route>>
    }
}
