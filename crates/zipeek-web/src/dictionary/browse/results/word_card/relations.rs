use zipeek_ui::typography::Typography;
use crate::app::Route;
use crate::dictionary::{DictionaryRelation, RelationDirection};
use yew::prelude::*;
use yew_router::prelude::Link;

#[derive(Properties, PartialEq)]
pub struct BrowseWordRelationsProps {
    pub relations: Vec<DictionaryRelation>,
}

#[function_component(BrowseWordRelations)]
pub fn browse_word_relations(props: &BrowseWordRelationsProps) -> Html {
    if props.relations.is_empty() {
        return Html::default();
    }
    html! {
        <section data-dictionary-relations="" class="space-y-1 text-sm">
            <h3 class={Typography::Heading.class()}>{"Related entries"}</h3>
            {for props.relations.iter().map(|relation| {
                let direction = match relation.direction {
                    RelationDirection::Outgoing => "\u{2192}",
                    RelationDirection::Incoming => "\u{2190}",
                };
                html! {
                    <p data-relation-direction={match relation.direction { RelationDirection::Outgoing => "outgoing", RelationDirection::Incoming => "incoming" }}>
                        <span class="text-muted">{format!("{} {direction} ", relation.relation_type.label())}</span>
                        <Link<Route> to={Route::BrowseEntry { id: relation.target_entry_id }} classes="text-accent underline">{&relation.target_simplified}</Link<Route>>
                        if let Some(order) = relation.target_sense_order { <span class="text-muted">{format!(" (sense {order})")}</span> }
                    </p>
                }
            })}
        </section>
    }
}
