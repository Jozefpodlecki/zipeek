use super::*;

#[test]
fn filters_rank_exact_then_partial_and_exclude_selected_values() {
    let catalogue = FilterCatalogue::from_metadata(&[
        BrowseFilterMetadata { kind: BrowseFilterKind::Category, value: "animal-home".into(), label: "Animal homes".into() },
        BrowseFilterMetadata { kind: BrowseFilterKind::Category, value: "animal".into(), label: "Animals".into() },
    ]);
    let matches = catalogue.search(" ANIMAL ", &[]);
    assert_eq!(matches.get(0).unwrap().filter(), &BrowseFilter::Lexical(LexicalFilter::Category("animal".into())));
    let selected = [matches.get(0).unwrap().filter().clone()];
    let remaining = catalogue.search("animal", &selected);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining.get(0).unwrap().label(), "Topic: Animal homes");
    assert!(catalogue.search_lexical("Search", &[]).is_empty());
    assert!(!catalogue.search("Search", &[]).is_empty());
}

#[test]
fn recognition_input_change_invalidates_pending_results() {
    let mut state = RecognitionWorkflow::default();
    assert!(!state.apply(RecognitionAction::Begin(RecognitionEngine::Strokes)));
    state.apply(RecognitionAction::InputChanged { input: InputKind::Drawing, can_undo: true });
    state.apply(RecognitionAction::Begin(RecognitionEngine::Strokes));
    let generation = state.generation;
    assert!(!state.apply(RecognitionAction::Begin(RecognitionEngine::Ai)));
    state.apply(RecognitionAction::InputChanged { input: InputKind::Image, can_undo: false });
    assert!(!state.apply(RecognitionAction::Completed { generation, hits: vec![] }));
    assert!(!state.apply(RecognitionAction::Begin(RecognitionEngine::Strokes)));
    state.apply(RecognitionAction::Begin(RecognitionEngine::Ai));
    let generation = state.generation;
    state.apply(RecognitionAction::Failed { generation, reason: "unavailable".into() });
    assert_eq!(state.error.as_ref().unwrap().engine, Some(RecognitionEngine::Ai));
    assert!(!state.apply(RecognitionAction::Completed { generation, hits: vec![] }));
}
