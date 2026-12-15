use std::collections::BTreeSet;
use std::fmt::Debug;

use zipeek_core::practice::ExerciseVariant;

use super::*;

const SEED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../zipeek-db-gen/src/reference_data/exercise_catalogue.sql"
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

fn registry_id(table: &str, key: &str) -> String {
    let prefix = format!("INSERT INTO {table} VALUES (");
    let key = quoted(key);
    SEED.lines()
        .find_map(|line| {
            let (id, rest) = line.strip_prefix(prefix.as_str())?.split_once(", ")?;
            let tail = rest.strip_prefix(key.as_str())?;
            (tail == ");" || tail.starts_with(", ")).then_some(id)
        })
        .unwrap_or_else(|| panic!("missing {table} code {key}"))
        .to_owned()
}

fn row(table: &str, values: &[String]) -> String {
    format!("INSERT INTO {table} VALUES ({});", values.join(", "))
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
        expected.insert(row("exercise_categories", &[
            registry_id("exercise_categories", category.slug()), quoted(category.slug()),
            quoted(category.title()), ordinal.to_string(),
        ]));
    }
    for definition in DEFINITIONS.iter().filter(|d| d.identity != ExerciseId::TestExercise) {
        let p = definition.presentation;
        let key = quoted(definition.id());
        let version = definition.version.to_string();
        let playlist_order = PRACTICE_PLAYLIST_ORDER.iter()
            .position(|id| *id == definition.id()).unwrap().to_string();
        let suffix = format!(", {key}, {version});");
        let implementation_id = SEED.lines()
            .find_map(|line| line.strip_prefix("INSERT INTO exercise_implementations VALUES (")?.strip_suffix(suffix.as_str()))
            .expect("registered implementation").to_owned();
        expected.insert(row("exercise_implementations", &[
            implementation_id.clone(), key.clone(), version.clone(),
        ]));
        expected.insert(row("exercise_definitions", &[
            key.clone(), implementation_id,
            registry_id("exercise_categories", p.category.slug()),
            registry_id("exercise_material_capabilities", &code(definition.material)),
            registry_id("exercise_verdict_authorities", &code(definition.verdict_authority)),
            quoted(p.title), quoted(p.description), quoted(&code(p.icon)), quoted(p.tab),
            p.quick.to_string(), p.configuration_order.to_string(), playlist_order,
            quoted(definition.description), quoted(definition.visible_input_contract),
            quoted(definition.learner_output_contract), "true".into(),
        ]));
        assert!(!definition.interactions.is_empty());
        let prefix = format!("INSERT INTO exercise_interactions VALUES ({key}, ");
        let actual_mechanics: BTreeSet<_> = SEED.lines()
            .filter_map(|line| line.strip_prefix(prefix.as_str()))
            .map(|line| line.split(", ").nth(1).unwrap().to_owned())
            .collect();
        let expected_mechanics: BTreeSet<_> = definition.interactions.iter()
            .map(|mechanic| registry_id("exercise_interaction_types", mechanic.code()))
            .collect();
        assert_eq!(actual_mechanics, expected_mechanics);
        let hosts: &[&str] = match definition.session_host {
            SessionHost::Fixed => &["fixed"],
            SessionHost::FixedAndEndless => &["fixed", "endless"],
        };
        for host in hosts {
            expected.insert(row("exercise_hosts", &[
                key.clone(), registry_id("exercise_session_hosts", host),
            ]));
        }
        let default = definition.material.default_preparation();
        let preparations = [Some(default), definition.material.saved_preparation()];
        for preparation in preparations.into_iter().flatten() {
            let preparation_id = registry_id("exercise_preparation_kinds", &code(preparation));
            expected.insert(row("exercise_preparations", &[
                key.clone(), preparation_id.clone(), (preparation == default).to_string(),
            ]));
            for service in preparation.preparation_services(definition.external_services) {
                expected.insert(row("exercise_preparation_services", &[
                    key.clone(), preparation_id.clone(),
                    registry_id("exercise_external_services", &code(service)),
                ]));
            }
        }
    }
    let actual: BTreeSet<_> = SEED.lines()
        .filter(|line| tables.iter().any(|table| line.starts_with(&format!("INSERT INTO {table} VALUES ("))))
        .map(str::to_owned).collect();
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
        expected.insert(row("exercise_variants", &[
            exercise.clone(), token.clone(), order.to_string(),
        ]));
        let (prompt, answer) = variant.modalities();
        for (role, modality) in roles.into_iter().zip([prompt, answer]) {
            expected.insert(row("exercise_variant_stimuli", &[
                exercise.clone(), token.clone(), quoted(role),
                registry_id("exercise_modalities", &code(modality)),
            ]));
        }
    }
    let actual: BTreeSet<_> = SEED.lines()
        .filter(|line| line.starts_with("INSERT INTO exercise_variants VALUES (") ||
            line.starts_with("INSERT INTO exercise_variant_stimuli VALUES ("))
        .map(str::to_owned).collect();
    assert_eq!(actual, expected);
}
