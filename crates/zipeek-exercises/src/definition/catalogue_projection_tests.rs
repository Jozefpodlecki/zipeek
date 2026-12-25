use std::collections::BTreeSet;
use std::fmt::Debug;

use zipeek_core::practice::ExerciseVariant;

use super::*;

const SEED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../zipeek-db-gen/src/reference_data/reference_data.sql"
));

fn quoted(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn code(value: impl Debug) -> String {
    let mut result = String::new();
    for (index, character) in format!("{value:?}").chars().enumerate() {
        if index > 0 && character.is_ascii_uppercase() {
            result.push('_');
        }
        result.push(character.to_ascii_lowercase());
    }
    result
}

fn seed_rows(table: &str) -> impl Iterator<Item = &str> {
    let prefix = format!("INSERT INTO {table} (");
    SEED.lines()
        .skip_while(move |line| !line.starts_with(&prefix))
        .skip_while(|line| !line.trim_end().ends_with("VALUES"))
        .skip(1)
        .take_while(|line| line.starts_with("    ("))
        .map(|line| {
            line.trim()
                .trim_end_matches([',', ';'])
                .strip_prefix('(')
                .and_then(|row| row.strip_suffix(')'))
                .expect("formatted seed tuple")
        })
}

fn registry_id(table: &str, key: &str) -> String {
    let key = quoted(key);
    seed_rows(table)
        .find_map(|row| {
            let (id, rest) = row.split_once(", ")?;
            let tail = rest.strip_prefix(key.as_str())?;
            (tail.is_empty() || tail.starts_with(", ")).then_some(id)
        })
        .unwrap_or_else(|| panic!("missing {table} code {key}"))
        .to_owned()
}

fn row(table: &str, values: &[String]) -> String {
    format!("{table}: {}", values.join(", "))
}

fn actual_rows(tables: &[&str]) -> BTreeSet<String> {
    tables
        .iter()
        .flat_map(|table| seed_rows(table).map(move |row| format!("{table}: {row}")))
        .collect()
}

#[test]
fn database_projection_matches_every_production_definition_and_preparation_route() {
    let tables = [
        "exercise_categories",
        "exercise_definitions",
        "exercise_implementations",
        "exercise_hosts",
        "exercise_preparations",
        "exercise_preparation_services",
    ];
    let mut expected = BTreeSet::new();
    for (ordinal, category) in ExerciseCategory::ALL.into_iter().enumerate() {
        expected.insert(row(
            "exercise_categories",
            &[
                registry_id("exercise_categories", category.slug()),
                quoted(category.slug()),
                quoted(category.title()),
                ordinal.to_string(),
            ],
        ));
    }
    for definition in DEFINITIONS
        .iter()
        .filter(|d| d.identity != ExerciseId::TestExercise)
    {
        let p = definition.presentation;
        let key = quoted(definition.id());
        let version = definition.version.to_string();
        let playlist_order = PRACTICE_PLAYLIST_ORDER
            .iter()
            .position(|id| *id == definition.id())
            .unwrap()
            .to_string();
        let suffix = format!(", {key}, {version}");
        let implementation_id = seed_rows("exercise_implementations")
            .find_map(|row| row.strip_suffix(suffix.as_str()))
            .expect("registered implementation")
            .to_owned();
        expected.insert(row(
            "exercise_implementations",
            &[implementation_id.clone(), key.clone(), version.clone()],
        ));
        expected.insert(row(
            "exercise_definitions",
            &[
                key.clone(),
                implementation_id,
                registry_id("exercise_categories", p.category.slug()),
                registry_id("exercise_material_capabilities", definition.material.code()),
                registry_id(
                    "exercise_verdict_authorities",
                    definition.verdict_authority.code(),
                ),
                quoted(p.title),
                quoted(p.description),
                quoted(&code(p.icon)),
                quoted(p.tab),
                p.quick.to_string(),
                p.configuration_order.to_string(),
                playlist_order,
                quoted(definition.description),
                quoted(definition.visible_input_contract),
                quoted(definition.learner_output_contract),
                "true".into(),
            ],
        ));
        assert!(!definition.interactions.is_empty());
        let prefix = format!("{key}, ");
        let actual_mechanics: BTreeSet<_> = seed_rows("exercise_interactions")
            .filter_map(|line| line.strip_prefix(prefix.as_str()))
            .map(|line| line.split(", ").nth(1).unwrap().to_owned())
            .collect();
        let expected_mechanics: BTreeSet<_> = definition
            .interactions
            .iter()
            .map(|mechanic| registry_id("exercise_interaction_types", mechanic.code()))
            .collect();
        assert_eq!(actual_mechanics, expected_mechanics);
        let hosts: &[&str] = match definition.session_host {
            SessionHost::Fixed => &["fixed"],
            SessionHost::FixedAndEndless => &["fixed", "endless"],
        };
        for host in hosts {
            expected.insert(row(
                "exercise_hosts",
                &[key.clone(), registry_id("exercise_session_hosts", host)],
            ));
        }
        let default = definition.material.default_preparation();
        let preparations = [
            Some(default),
            definition.material.saved_preparation(),
            (definition.id() == "sentence-builder")
                .then_some(crate::material::PreparationKind::Vocabulary),
        ];
        for preparation in preparations.into_iter().flatten() {
            let preparation_id = registry_id("exercise_preparation_kinds", preparation.code());
            expected.insert(row(
                "exercise_preparations",
                &[
                    key.clone(),
                    preparation_id.clone(),
                    (preparation == default).to_string(),
                ],
            ));
            let services = if definition.id() == "sentence-builder"
                && preparation == crate::material::PreparationKind::Vocabulary
            {
                &[crate::definition::ExternalService::AiText][..]
            } else {
                preparation.preparation_services(definition.external_services)
            };
            for service in services {
                expected.insert(row(
                    "exercise_preparation_services",
                    &[
                        key.clone(),
                        preparation_id.clone(),
                        registry_id("exercise_external_services", &code(service)),
                    ],
                ));
            }
        }
    }
    let actual = actual_rows(&tables);
    assert_eq!(actual, expected);
}

#[test]
fn database_modality_variants_match_the_existing_canonical_taxonomy() {
    let mut expected = BTreeSet::new();
    let mut matching_order = 0;
    let mut choice_order = 0;
    for variant in ExerciseVariant::CANONICAL {
        let (exercise, roles, order) = if variant.is_mcq() {
            let order = choice_order;
            choice_order += 1;
            ("multiple-choice", ["prompt", "options"], order)
        } else {
            let order = matching_order;
            matching_order += 1;
            ("matching", ["left_tiles", "right_tiles"], order)
        };
        let exercise = quoted(exercise);
        let token = quoted(variant.seed_token());
        expected.insert(row(
            "exercise_variants",
            &[exercise.clone(), token.clone(), order.to_string()],
        ));
        let (prompt, answer) = variant.modalities();
        for (role, modality) in roles.into_iter().zip([prompt, answer]) {
            expected.insert(row(
                "exercise_variant_stimuli",
                &[
                    exercise.clone(),
                    token.clone(),
                    quoted(role),
                    registry_id("exercise_modalities", &code(modality)),
                ],
            ));
        }
    }
    let actual = actual_rows(&["exercise_variants", "exercise_variant_stimuli"]);
    assert_eq!(actual, expected);
}
