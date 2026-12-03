use js_sys::encode_uri_component;
use yew::prelude::*;
use crate::dictionary::BrowseRelation;

#[derive(Properties, PartialEq)]
pub(super) struct RelationsProps {
    pub relations: Vec<BrowseRelation>,
}

#[function_component(SpotlightRelations)]
pub(super) fn spotlight_relations(props: &RelationsProps) -> Html {
    let relations = &props.relations;
    if !relations.is_empty() {
        html! {
            <div
                data-word-cross-reference=""
                class="flex flex-wrap items-center justify-center gap-x-4 gap-y-1 text-sm text-muted"
            >
                {for relations.iter().map(|reference| {
                    let reference_link = format!("#/browse?query={}", encode_uri_component(&reference.target_simplified));
                    html! {
                        <span
                            class="inline-flex items-center gap-1"
                            title={reference.source_annotation.clone()}
                        >
                            {reference.relation_type.label()}{" "}
                            <a
                                href={reference_link}
                                lang="zh-Hans"
                                class="font-medium text-accent underline decoration-accent/40 underline-offset-4 hover:decoration-accent"
                                title="Look up this expression in Dictionary"
                            >
                                {&reference.target_simplified}
                            </a>
                        </span>
                    }
                })}
            </div>
        }
    } else {
        Html::default()
    }
}
