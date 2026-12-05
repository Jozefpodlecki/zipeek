#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonalNameKind {
    ChineseSurname,
    ForeignSurname,
    GivenName,
    PersonalName,
}

impl PersonalNameKind {
    pub fn from_categories(categories: &[String]) -> Option<Self> {
        [
            ("chinese_surnames", Self::ChineseSurname),
            ("foreign_surnames", Self::ForeignSurname),
            ("given_names", Self::GivenName),
            ("personal_names", Self::PersonalName),
        ]
        .into_iter()
        .find_map(|(slug, kind)| {
            categories
                .iter()
                .any(|category| category == slug)
                .then_some(kind)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::PersonalNameKind;

    #[test]
    fn specific_surname_categories_win_over_parent_categories_in_any_order() {
        for categories in [
            vec!["personal_names".to_owned(), "chinese_surnames".to_owned()],
            vec!["chinese_surnames".to_owned(), "personal_names".to_owned()],
        ] {
            assert_eq!(
                PersonalNameKind::from_categories(&categories),
                Some(PersonalNameKind::ChineseSurname)
            );
        }
        assert_eq!(
            PersonalNameKind::from_categories(&["foreign_surnames".to_owned()]),
            Some(PersonalNameKind::ForeignSurname)
        );
    }

    #[test]
    fn proper_nouns_and_identified_people_are_not_assumed_to_be_surnames() {
        assert_eq!(PersonalNameKind::from_categories(&[]), None);
        assert_eq!(
            PersonalNameKind::from_categories(&[
                "proper_noun".to_owned(),
                "people".to_owned(),
                "named_entities".to_owned()
            ]),
            None
        );
        assert_eq!(
            PersonalNameKind::from_categories(&["given_names".to_owned()]),
            Some(PersonalNameKind::GivenName)
        );
    }
}
