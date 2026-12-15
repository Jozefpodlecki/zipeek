use super::super::{SessionLaunchError, SessionLaunchSpec};
use super::MaterialResolver;
use zipeek_services::practice::VocabularySelection;
use std::collections::BTreeSet;
use zipeek_application::practice::{MaterialResolution, SessionVocabulary, VocabularyPopulation};
use zipeek_application::practice::session::SessionRequirements;
use zipeek_core::WordId;
use zipeek_exercises::practice_draft::{VocabularyCollectionRef, VocabularyMaterial};

impl MaterialResolver {
    async fn collect_composed_ids(
        &self,
        material: &VocabularyMaterial,
        spec: &SessionLaunchSpec,
    ) -> Result<BTreeSet<WordId>, SessionLaunchError> {
        let mut collections = spec.personal_collections().clone();
        for reference in &material.collections {
            if let VocabularyCollectionRef::Acquired(id) = reference {
                let members = self
                    .materials
                    .acquired_vocabulary_ids(&self.database, id)
                    .await?;
                collections.insert(reference.clone(), members.into_iter().collect());
            }
        }
        let recall = if material.include_recall {
            self.recall.snapshot().await?
        } else {
            Vec::new()
        };
        Ok(VocabularyPopulation::membership(
            material,
            &collections,
            &recall,
        )?)
    }

    pub(super) async fn inspect_vocabulary(
        &self,
        spec: &SessionLaunchSpec,
        requirements: &SessionRequirements,
    ) -> Result<MaterialResolution, SessionLaunchError> {
        let Some(source) = &spec.plan().vocabulary else {
            return Ok(MaterialResolution::new(
                SessionVocabulary::none(),
                0,
                0,
                BTreeSet::new(),
                false,
            ));
        };
        let material = VocabularyMaterial::from_source(source);
        let ids = self.collect_composed_ids(&material, spec).await?;
        let existing = self
            .practice
            .practice_existing_words(&ids)
            .await?
            .into_iter()
            .map(|word| word.id)
            .collect::<BTreeSet<_>>();
        let words = self.practice.practice_eligible_words_by_ids(&ids).await?;
        let mut population = VocabularyPopulation {
            selected: ids.clone(),
            existing,
            eligible: words.iter().map(|word| word.id).collect(),
            ..Default::default()
        };
        if let Some(filters) = &material.dictionary {
            population.matching_overlap = self
                .practice
                .practice_matching_ids_in_filters(filters, &ids)
                .await?
                .len();
            population.eligible_overlap = self
                .practice
                .practice_eligible_words_in_filtered_set(filters, &ids)
                .await?
                .len();
            population.dictionary_matching = self.practice.practice_matching_count(filters).await?;
            population.dictionary_eligible =
                self.practice.practice_filter_count(filters).await? as usize;
        }
        let mut resolution = MaterialResolution::for_vocabulary(&material, population)?;
        if resolution.vocabulary.is_empty() {
            return Ok(resolution);
        }
        let selection = VocabularySelection::from_vocabulary(&resolution.vocabulary)?;
        let pool = selection.load_for_quiz(&self.practice).await?;
        resolution.resolve_word_candidates(spec.plan(), spec.request().options(), &pool)?;
        for coverage in self.practice.graphic_material_coverage(&pool, requirements).await? {
            if let Err(error) = coverage.validate() {
                resolution.failures.push(error);
            }
        }
        for format in spec.draft().active_formats() {
            let candidates = selection
                .quiz_candidates(&self.practice, 0, format.needs_image())
                .await?;
            resolution.resolve_quiz_candidates(format, spec.request().options(), &candidates)?;
        }
        Ok(resolution)
    }
}
