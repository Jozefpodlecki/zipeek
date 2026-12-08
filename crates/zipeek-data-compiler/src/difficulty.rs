use std::{fs, path::Path};

use zipeek_data_protocol::difficulty::{
    DifficultyCalibration, DifficultyDataset, DifficultyEntity, DifficultyFramework,
    DifficultyLevel, DifficultyMetrics,
};

use crate::{
    error::{CompilerError, Result},
    jsonl::{io_error, read_json, read_records, write_json, write_records},
};

pub(crate) fn read_dataset(directory: &Path) -> Result<DifficultyDataset> {
    let framework: DifficultyFramework = read_json(&directory.join("framework.json"))?;
    let levels: Vec<DifficultyLevel> = read_json(&directory.join("scale.json"))?;
    let mut definitions = Vec::new();
    for (name, entity) in [
        ("hanzi.json", DifficultyEntity::Hanzi),
        ("vocabulary.json", DifficultyEntity::Vocabulary),
        ("grammar.json", DifficultyEntity::Grammar),
    ] {
        let path = directory.join(name);
        let definition: DifficultyMetrics = read_json(&path)?;
        if definition.entity_type != entity {
            return Err(CompilerError::Input {
                path,
                reason: "wrong entity type".into(),
            });
        }
        definitions.push(definition);
    }
    let calibration: DifficultyCalibration = read_json(&directory.join("calibration.json"))?;
    let assessments_path = directory.join("assessments.jsonl");
    let assessments = if assessments_path
        .try_exists()
        .map_err(|error| io_error(&assessments_path, error))?
    {
        read_records(&assessments_path)?
    } else {
        Vec::new()
    };
    let dataset = DifficultyDataset {
        framework,
        levels,
        definitions,
        calibration,
        assessments,
    };
    dataset.validate().map_err(|error| CompilerError::Input {
        path: directory.to_path_buf(),
        reason: error.to_string(),
    })?;
    Ok(dataset)
}

pub(crate) fn write_dataset(directory: &Path, dataset: &DifficultyDataset) -> Result<()> {
    fs::create_dir(directory).map_err(|error| io_error(directory, error))?;
    write_json(&directory.join("framework.json"), &dataset.framework)?;
    write_json(&directory.join("scale.json"), &dataset.levels)?;
    for (name, entity) in [
        ("hanzi.json", DifficultyEntity::Hanzi),
        ("vocabulary.json", DifficultyEntity::Vocabulary),
        ("grammar.json", DifficultyEntity::Grammar),
    ] {
        let definition = dataset
            .definition(entity)
            .map_err(|error| CompilerError::Input {
                path: directory.to_path_buf(),
                reason: error.to_string(),
            })?;
        write_json(&directory.join(name), definition)?;
    }
    write_json(&directory.join("calibration.json"), &dataset.calibration)?;
    if !dataset.assessments.is_empty() {
        write_records(&directory.join("assessments.jsonl"), &dataset.assessments)?;
    }
    Ok(())
}

pub(crate) fn validate(directory: &Path) -> Result<()> {
    let dataset = read_dataset(directory)?;
    println!(
        "Difficulty methodology v{}: {} metrics, {} illustrative examples, {} assessments",
        dataset.framework.version,
        dataset
            .definitions
            .iter()
            .map(|definition| definition.metrics.len())
            .sum::<usize>(),
        dataset.calibration.examples.len(),
        dataset.assessments.len(),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn canonical_methodology_and_scoring() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/difficulty");
        validate(&directory).unwrap();
        let definition: DifficultyMetrics = read_json(&directory.join("vocabulary.json")).unwrap();
        let mut values = definition
            .metrics
            .iter()
            .map(|metric| (metric.id.clone(), Some(4)))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(definition.score(&values).unwrap().hundredths, Some(400));
        values.insert("frequency".into(), Some(6));
        values.insert("grammatical".into(), Some(5));
        let rounded = definition.score(&values).unwrap();
        assert_eq!(rounded.hundredths, Some(450));
        assert_eq!(rounded.level, Some(5));
        values.insert("frequency".into(), None);
        let partial = definition.score(&values).unwrap();
        assert_eq!(partial.assessed_weight, 80);
        assert_eq!(partial.hundredths, None);
        assert_eq!(partial.level, None);
        values.insert("frequency".into(), Some(0));
        assert!(definition.score(&values).is_err());
        values.insert("frequency".into(), Some(4));
        values.insert("unknown".into(), Some(4));
        assert!(definition.score(&values).is_err());
    }

    #[test]
    fn invalid_methodologies_are_rejected() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/difficulty");
        let mut definition: DifficultyMetrics = read_json(&directory.join("grammar.json")).unwrap();
        definition.metrics[0].weight -= 1;
        assert!(definition.validate().is_err());
        definition.metrics[0].weight += 1;
        definition.metrics[0].rubric.pop();
        assert!(definition.validate().is_err());
    }
}
