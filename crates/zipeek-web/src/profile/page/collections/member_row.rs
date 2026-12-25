use zipeek_plugin_web::speech::ListenButton;
use yew::prelude::*;
use zipeek_core::material::AcquisitionKind;
use zipeek_db::world::MaterialPreview;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MemberRowProps {
    pub row: MaterialPreview,
}

#[function_component(MemberRow)]
pub fn member_row(props: &MemberRowProps) -> Html {
    let row = &props.row;
    let speakable = matches!(
        row.membership.kind,
        AcquisitionKind::Vocabulary | AcquisitionKind::Character
    );
    html! {
        <li
            class="flex items-start gap-3 py-3"
            data-material-member={row.membership.material_id.clone()}
        >
            <div class="min-w-0 flex-1 space-y-1">
                <div class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                    <span class="text-lg font-semibold text-ink wrap-break-word">{&row.label}</span>
                    if !row.pronunciation.is_empty() {
                        <span class="text-sm text-accent">{&row.pronunciation}</span>
                    }
                </div>
                if !row.explanation.is_empty() {
                    <p class="text-sm leading-relaxed text-muted whitespace-pre-line">{&row.explanation}</p>
                }
                if !row.example.is_empty() {
                    <p class="text-sm leading-relaxed text-ink whitespace-pre-line">{&row.example}</p>
                }
                if !row.translation.is_empty() {
                    <p class={Typography::BodyMuted.class()}>{&row.translation}</p>
                }
            </div>
            if speakable {
                <ListenButton
                    hanzi={row.label.clone()}
                    pinyin={(!row.pronunciation.is_empty() && !row.pronunciation.contains(" · ")).then(|| AttrValue::from(row.pronunciation.clone()))}
                    compact={true}
                />
            }
        </li>
    }
}
