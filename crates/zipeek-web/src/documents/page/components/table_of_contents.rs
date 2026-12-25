use yew::prelude::*;
use zipeek_docs::DocumentHeading;
use zipeek_ui::button::Button;

use crate::shared::ui::use_scroller;

#[derive(Properties, PartialEq)]
pub struct TableOfContentsProps {
    pub toc: Vec<DocumentHeading>,
}

#[function_component(DocsTableOfContents)]
pub fn docs_table_of_contents(props: &TableOfContentsProps) -> Html {
    let scroller = use_scroller();
    if props.toc.is_empty() {
        return Html::default();
    }
    let aside_classes = classes!(
        "hidden",
        "xl:block",
        "xl:sticky",
        "xl:top-[4.5rem]",
        "xl:h-[calc(100dvh-4.5rem)]",
        "xl:overflow-auto",
        "border-l",
        "border-line",
        "p-5",
    );
    let headings = props
        .toc
        .iter()
        .map(|heading| {
            let id = heading.id.clone();
            let scroller = scroller.clone();
            let onclick = Callback::from(move |_| {
                scroller.to_id(&id);
            });
            let heading_classes = classes!(
                "block",
                "w-full",
                "rounded-md",
                "text-left",
                "text-sm",
                "py-1",
                "hover:text-accent",
                if heading.level > 1 {
                    "pl-3"
                } else {
                    "font-semibold"
                },
            );
            html! {
                <Button
                    key={heading.id.clone()}
                    class={heading_classes}
                    on_click={onclick}
                >
                    <>{&heading.title}</>
                </Button>
            }
        })
        .collect::<Html>();
    html! {
        <aside
            aria-label="On this page"
            class={aside_classes}
        >
            <h2 class="text-sm font-bold mb-4">{"On this page"}</h2>
            {headings}
        </aside>
    }
}
