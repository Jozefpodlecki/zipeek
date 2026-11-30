use yew::prelude::*;

use super::super::tessellation::{self, Point};

#[derive(Properties, PartialEq)]
pub struct CharactersMosaicProps {
    pub selected: usize,
    pub on_select: Callback<usize>,
}

#[function_component(CharactersMosaic)]
pub fn characters_mosaic(props: &CharactersMosaicProps) -> Html {
    let paths = use_memo((), |_| {
        let points: Vec<Point> = (0..100)
            .map(|index| {
                let column = index % 10;
                let row = index / 10;
                let dx = ((index * 37 + 11) % 17) as f64 - 8.0;
                let dy = ((index * 19 + 7) % 17) as f64 - 8.0;
                Point { x: (column as f64 + 0.5) * 100.0 + dx, y: (row as f64 + 0.5) * 60.0 + dy }
            })
            .collect();
        tessellation::voronoi(&points)
            .iter()
            .map(|polygon| tessellation::curved_path(polygon))
            .collect::<Vec<_>>()
    });
    html! {
        <div data-characters-mosaic="" class="min-w-0 overflow-hidden rounded-2xl border border-line bg-surface shadow-lg lg:h-full">
            <svg viewBox="0 0 1000 600" preserveAspectRatio="none" class="block aspect-[5/3] h-auto w-full lg:aspect-auto lg:h-full" role="group" aria-label="Characters and radicals mosaic with 100 selectable collections">
                {for paths.iter().enumerate().map(|(index, path)| {
                    let active = index == props.selected;
                    let first = (index * 214 + 99) / 100 + 1;
                    let last = ((index + 1) * 214 + 99) / 100;
                    let label = format!("Collection {}: Kangxi radicals {} to {} and associated characters", index + 1, first, last);
                    let on_select = props.on_select.clone();
                    let onclick = Callback::from(move |_: MouseEvent| on_select.emit(index));
                    let on_select = props.on_select.clone();
                    let onkeydown = Callback::from(move |event: KeyboardEvent| {
                        if event.key() == "Enter" || event.key() == " " {
                            event.prevent_default();
                            on_select.emit(index);
                        }
                    });
                    html! {
                        <path key={index} d={path.clone()} data-character-region={format!("characters-{}",index+1)} role="button" tabindex="0" aria-label={label.clone()} aria-pressed={active.to_string()}
                            fill="var(--mosaic-cover)" fill-opacity={if active {"0.25"} else {"0.6"}}
                            stroke={if active {"var(--mosaic-selected)"} else {"var(--mosaic-edge)"}}
                            stroke-width={if active {"3"} else {"1.2"}}
                            class="cursor-pointer transition-[fill-opacity,stroke] hover:fill-opacity-35 focus:outline-none focus:stroke-[var(--mosaic-selected)]"
                            {onclick} {onkeydown}>
                            <title>{label}</title>
                        </path>
                    }
                })}
            </svg>
        </div>
    }
}
