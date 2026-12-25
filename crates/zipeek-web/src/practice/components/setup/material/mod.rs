mod grammar_picker;
mod picker;
mod sentences;
mod vocabulary;
pub use vocabulary::{MaterialPreview, PracticeVocabularyPanel};

pub use sentences::{BuilderSentenceMaterial, PracticeSentenceMaterial};

use grammar_picker::GrammarPatternPicker;
use yew::functional::use_state;
use yew::{Callback, Html, Properties, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_application::practice::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::config::CONFIG_CHOICE_CLASS;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::typography::Typography;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GrammarGroup {
    Transformation,
    Narrative,
}

#[derive(Properties, PartialEq)]
pub struct GrammarMaterialProps {
    pub transformation: bool,
    pub narrative: bool,
    pub material: PracticeMaterial,
    pub on_edit: Callback<GrammarMaterialEdit>,
}

#[function_component(GrammarMaterial)]
pub fn grammar_material(props: &GrammarMaterialProps) -> Html {
    let active = use_state(|| GrammarGroup::Transformation);
    let group = if !props.transformation {
        GrammarGroup::Narrative
    } else if !props.narrative {
        GrammarGroup::Transformation
    } else {
        *active
    };
    let (selection, on_change, label, key) = match group {
        GrammarGroup::Transformation => (
            props.material.transformation_grammar.clone(),
            props.on_edit.reform(GrammarMaterialEdit::Transformation),
            "Sentence Transformation",
            "transformation",
        ),
        GrammarGroup::Narrative => (
            props.material.narrative_grammar.clone(),
            props.on_edit.reform(GrammarMaterialEdit::Narrative),
            "Stories, reading and conversations",
            "narrative",
        ),
    };
    if !props.transformation && !props.narrative {
        return Html::default();
    }
    html! {
        <section
            class={PanelStyle::Surface.class()}
            data-practice-grammar-material=""
            aria-label="Grammar material"
        >
            <h3 class="flex items-center gap-2 font-semibold">
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="18px"
                    height="18px"
                />
                {"Grammar patterns"}
            </h3>
            if props.transformation && props.narrative {
                <div
                    class="flex flex-wrap gap-2"
                    role="group"
                    aria-label="Exercises using grammar patterns"
                >
                    {for [(GrammarGroup::Transformation, "Sentence Transformation", "transformation"), (GrammarGroup::Narrative, "Stories, reading and conversations", "narrative")].into_iter().map(|(candidate, title, id)| {
                        let active = active.clone();
                        let on_click = Callback::from(move |_| active.set(candidate));
                        html! {
                            <Button
                                class={CONFIG_CHOICE_CLASS}
                                label={title}
                                pressed={(group == candidate).to_string()}
                                {on_click}
                                data={DataAttributes::default().with("data-grammar-material-group", id)}
                            >
                                <span>
                                    {title}
                                </span>
                            </Button>
                        }
                    })}
                </div>
            }
            <p class={Typography::Caption.class()}>
                {format!("Choose patterns for {label}. Use all patterns or select a focused subset.")}
            </p>
            <GrammarPatternPicker
                key={key}
                selected={selection}
                {on_change}
            />
        </section>
    }
}
