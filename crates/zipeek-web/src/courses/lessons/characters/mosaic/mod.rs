mod geometry;

use yew::prelude::*;

use geometry::regions;

#[derive(Properties, PartialEq)]
pub struct CharactersMosaicProps {
    pub selected: usize,
    pub on_select: Callback<usize>,
}

#[function_component(CharactersMosaic)]
pub fn characters_mosaic(props: &CharactersMosaicProps) -> Html {
    let regions = use_memo((), |_| regions());

    html! {
        <div
            data-characters-mosaic=""
            class="min-w-0 overflow-hidden rounded-2xl border border-line bg-surface shadow-lg lg:h-full"
        >
            <svg
                viewBox="0 0 1000 600"
                preserveAspectRatio="xMidYMid slice"
                class="block aspect-[5/3] h-auto w-full lg:aspect-auto lg:h-full"
                role="group"
                aria-label="Characters and radicals mosaic with 100 selectable collections"
            >
                <image
                    href="courses/characters-radicals-landscape.png"
                    x="0"
                    y="0"
                    width="1000"
                    height="600"
                    preserveAspectRatio="xMidYMid slice"
                    class="pointer-events-none"
                />
                {for regions.iter().map(|region| {
                    let active = region.order - 1 == props.selected;
                    let first = (region.order - 1) * 214 / 100 + 1;
                    let last = (region.order * 214).div_ceil(100);
                    let label = format!(
                        "Collection {}: Kangxi radicals {} to {} and associated characters",
                        region.order,
                        first,
                        last,
                    );
                    let region_index = region.order - 1;
                    let on_select = props.on_select.clone();
                    let choose = Callback::from(move |_: ()| on_select.emit(region_index));
                    let onclick = {
                        let choose = choose.clone();
                        Callback::from(move |_: MouseEvent| choose.emit(()))
                    };
                    let onkeydown = Callback::from(move |event: KeyboardEvent| {
                        if event.key() == "Enter" || event.key() == " " {
                            event.prevent_default();
                            choose.emit(());
                        }
                    });
                    html! {
                        <path
                            key={region.id.clone()}
                            d={region.path.clone()}
                            data-character-region={region.id.clone()}
                            role="button"
                            tabindex="0"
                            aria-label={label.clone()}
                            aria-pressed={active.to_string()}
                            fill="var(--mosaic-cover)"
                            fill-opacity={if active {"0.22"} else {"0.58"}}
                            stroke={if active {"var(--mosaic-selected)"} else {"var(--mosaic-edge)"}}
                            stroke-width={if active {"2.8"} else {"1.1"}}
                            class="cursor-theme-pointer transition-[fill-opacity,stroke] duration-200 focus:outline-none focus:stroke-[var(--mosaic-selected)] hover:stroke-[var(--mosaic-selected)] hover:fill-opacity-40"
                            {onclick}
                            {onkeydown}
                        >
                            <title>{label}</title>
                        </path>
                    }
                })}
            </svg>
        </div>
    }
}
