use yew::prelude::*;
use zipeek_core::PersonalNameKind;

#[derive(Properties, PartialEq)]
pub struct SenseBadgesProps {
    pub codes: Vec<String>,
    pub categories: Vec<String>,
}

#[function_component(SenseBadges)]
pub fn sense_badges(props: &SenseBadgesProps) -> Html {
    let name = PersonalNameKind::from_categories(&props.categories);
    let codes = props
        .codes
        .iter()
        .filter(|code| name.is_none() || code.as_str() != "proper_noun")
        .collect::<Vec<_>>();
    if name.is_none() && codes.is_empty() {
        return Html::default();
    }
    let name_label = name.map(|kind| match kind {
        PersonalNameKind::ChineseSurname => ("Surname", "Chinese surname", "chinese_surnames"),
        PersonalNameKind::ForeignSurname => ("Surname", "Foreign surname", "foreign_surnames"),
        PersonalNameKind::GivenName => ("Given name", "Personal given name", "given_names"),
        PersonalNameKind::PersonalName => ("Name", "Personal name", "personal_names"),
    });
    html! {
        <span class="mt-1 flex flex-wrap justify-center gap-1" aria-label="Sense information" data-sense-badges="">
            if let Some((label, description, slug)) = name_label {
                <span class="rounded-md border border-line bg-raised px-2 py-0.5 text-xs font-medium text-muted"
                    title={description} data-name-kind={slug}>{label}</span>
            }
            {for codes.into_iter().map(|code| html! {
                <span class="rounded-md border border-line bg-raised px-2 py-0.5 text-xs font-medium text-muted capitalize">
                    {code.replace('_', " ")}
                </span>
            })}
        </span>
    }
}
