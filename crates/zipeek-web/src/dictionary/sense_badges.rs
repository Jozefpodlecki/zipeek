use yew::prelude::*;
use zipeek_core::PersonalNameKind;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::display::*;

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
        <BadgeGroup
            label="Sense information"
            data={DataAttributes::default().with("data-sense-badges", "")}
        >
            if let Some((label, description, slug)) = name_label {
                <Badge
                    title={description}
                    data={DataAttributes::default().with("data-name-kind", slug)}
                ><>{label}</></Badge>
            }
            {for codes.into_iter().map(|code| html! {
                <Badge class="capitalize"><>{code.replace('_', " ")}</></Badge>
            })}
        </BadgeGroup>
    }
}
