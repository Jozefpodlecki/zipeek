use yew::prelude::*;

const STROKES: [&str; 4] = [
    "M48 15 L55 25",
    "M18 35 L82 35",
    "M67 35 C63 60 43 78 19 88",
    "M33 44 C44 67 62 82 84 88",
];

#[derive(Properties, PartialEq)]
pub struct DictionaryPreparationProps {
    #[prop_or_default]
    pub embedded: bool,
}

#[function_component(DictionaryPreparation)]
pub fn dictionary_preparation(props: &DictionaryPreparationProps) -> Html {
    let content = html! {
        <section
            data-dictionary-preparation=""
            data-embedded={props.embedded.to_string()}
            class="dictionary-preparation"
            role="status"
            aria-live="polite"
            aria-busy="true"
            aria-label="Preparing your dictionary"
        >
            <div class="dictionary-preparation-glyph" aria-hidden="true">
                <svg viewBox="0 0 100 100" fill="none" focusable="false">
                    <path class="dictionary-preparation-grid" d="M50 4V96 M4 50H96" />
                    <g class="dictionary-preparation-guide">
                        {for STROKES.iter().map(|path| html! { <path d={*path} /> })}
                    </g>
                    <g class="dictionary-preparation-ink">
                        {for STROKES.iter().enumerate().map(|(index, path)| html! {
                            <path d={*path} pathLength="1" style={format!("--ink-delay: {}ms", index * 240)} />
                        })}
                    </g>
                </svg>
            </div>
            <div class="dictionary-preparation-copy">
                <p class="dictionary-preparation-title">{"Preparing your dictionary"}</p>
                <p class="dictionary-preparation-detail">{"Opening words and character guides."}</p>
            </div>
        </section>
    };
    if props.embedded {
        content
    } else {
        html! { <div data-loading="yew" class="loading-screen">{content}</div> }
    }
}
