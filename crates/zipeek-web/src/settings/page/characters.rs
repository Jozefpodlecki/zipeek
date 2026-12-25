use crate::appearance::CHARACTER_SIZES;
use crate::appearance::HANZI_FONTS;
use crate::appearance::character_size;
use crate::appearance::font_name;
use crate::platform::browser::use_document_root;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

#[function_component(CharacterSettings)]
pub fn character_settings() -> Html {
    let cap_browser_document = use_document_root();
    let cap_preferences = use_preferences_service();
    let initial_appearance = cap_preferences.appearance();
    let font = use_state(move || initial_appearance.font.key.to_owned());
    let character_size_value =
        use_state(move || initial_appearance.character_size.key().to_owned());
    let on_character_size = {
        let character_size_value = character_size_value.clone();
        let document = cap_browser_document.clone();
        let preferences = cap_preferences.clone();
        Callback::from(move |selected: String| {
            if character_size(&selected) != selected {
                return;
            }
            if let Err(error) = document.set_root_attribute("data-character-size", &selected) {
                log::warn!("Could not apply character size: {error:?}");
                return;
            }
            if let Err(error) = preferences.update(|settings| {
                settings.character_size = selected.clone();
            }) {
                log::warn!("Could not save character size: {error}");
                return;
            }
            character_size_value.set(selected);
        })
    };
    let on_font = {
        let font = font.clone();
        let browser_document = cap_browser_document.clone();
        let preferences = cap_preferences.clone();
        Callback::from(move |selected: String| {
            if !HANZI_FONTS.iter().any(|option| option.key == selected) {
                return;
            }
            if let Err(error) = browser_document.set_root_attribute("data-hanzi-font", &selected) {
                log::warn!("Could not apply Chinese font: {error:?}");
            }
            if let Err(error) = preferences.update(|settings| {
                settings.font = selected.clone();
            }) {
                log::warn!("Chinese font preference was not saved: {error}");
                return;
            }
            font.set(selected);
        })
    };
    html! {
    <div
                                               data-settings-characters=""
                                           >
                           <div
                               class="min-w-0 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-6"
                           >
                               <h2
                                   class={Typography::Subheading.class()}
                               >
                                   {"Chinese characters"}
                               </h2>
                               <p
                                   class="mt-2 text-sm text-muted"
                               >
                                   {"Choose a Chinese typeface. Additional fonts require local installation; missing fonts use a readable fallback."}
                               </p>
                               <p
                                   id="hanzi-font-label"
                                   class="mt-6 block text-sm font-semibold"
                               >
                                   {"Character font"}
                               </p>
                               <div
                                   role="group"
                                   aria-labelledby="hanzi-font-label"
                                   data-hanzi-font-options=""
                                   class="mt-2 grid min-w-0 gap-2"
                               >
                                   {for HANZI_FONTS.iter().map(|option| {
                                       let value = option.key;
                                       let label = option.name;
                                       let sample = "你好";
                                       let selected = font.as_str() == value;
                                       let choose = on_font.clone();
                                       let on_choose_font = Callback::from(move |_| choose.emit(value.to_owned()));
                                       let element_classes_2 = classes!(
                                                       "flex",
                                                       "min-h-20",
                                                       "min-w-0",
                                                       "flex-col",
                                                       "items-center",
                                                       "justify-center",
                                                       "gap-1",
                                                       "rounded-xl",
                                                       "border",
                                                       "px-2",
                                                       "py-2",
                                                       "text-sm",
                                                       if selected {"border-accent bg-accent-soft text-ink ring-1 ring-accent/40"} else {"border-line bg-raised hover:border-accent"},
                                                   );
                                       html! {
                                           <Segment
                                               key={value}
                                               selected={selected}
                                               on_select={on_choose_font}
                                               class={element_classes_2}
                                               data={DataAttributes::default().with("data-hanzi-font-option", value)}
                                           >
                                           <span
                                               lang="zh-Hans"
                                               data-font-preview={value}
                                               class="text-2xl"
                                           >
                                               {sample}
                                           </span><span
                                                   class={classes!(Typography::Heading.class(), "min-w-0", "break-words")}
                                               >
                                               {label}
                                               </span>
                                       </Segment>}
                                   })}
                               </div>
                               <p
                                   class="mt-2 text-xs text-muted"
                                   role="status"
                               >
                                   {format!("Selected: {}. This choice is saved on this device.", font_name(&font))}
                               </p>
                               <fieldset
                                   class="mt-5 space-y-2"
                                   data-character-size-settings=""
                               >
                                   <legend class="text-sm font-semibold">
                                       {"Practice character size"}
                                   </legend>
                                   <div class={FlowStyle::WrappingRow.class()}>
                                       {for CHARACTER_SIZES.iter().map(|(key, label)| {
                                           let selected = *key == character_size_value.as_str();
                                           let value = (*key).to_owned();
                                           let on_character_size = on_character_size.clone();
                                           let on_choose_size = Callback::from(move |_| {
                                               on_character_size.emit(value.clone());
                                           });
                                           let element_classes_3 = classes!(
                                                       "rounded-lg",
                                                       "min-h-11",
                                                       "border",
                                                       "px-4",
                                                       "py-2",
                                                       if selected {
                                                           "border-accent bg-accent-soft"
                                                       } else {
                                                           "border-line bg-raised"
                                                       }
                                                   );
                                           html! {
                                               <Segment
                                                   key={*key}
                                                   selected={selected}
                                                   class={element_classes_3}
                                                   on_select={on_choose_size}
                                                   data={DataAttributes::default().with("data-character-size-option", *key)}
                                               >
                                                   <>{*label}</>
                                               </Segment>
                                           }
                                       })}
                                   </div>
                                   <p class={Typography::Caption.class()}>
                                       {"Changes the Hanzi tiles in Character Builder, including their selected slots."}
                                   </p>
                               </fieldset>
                               <div
                                   class="mt-6 rounded-xl border border-line bg-raised p-3 text-center sm:p-6"
                               >
                                   <span
                                       class="block text-xs font-semibold uppercase tracking-widest text-muted"
                                   >
                                       {"Preview"}
                                   </span>
                                   <p
                                       lang="zh-Hans"
                                       class="mt-4 break-words text-[clamp(1.75rem,8cqi,3.75rem)] font-medium leading-relaxed"
                                   >
                                       {"你好世界 · 学习中文"}
                                   </p>
                                   <p
                                       lang="zh-Hant"
                                       class="mt-3 text-2xl text-muted"
                                   >
                                       {"繁體中文"}
                                   </p>
                               </div>
                           </div>
               </div>     }
}
