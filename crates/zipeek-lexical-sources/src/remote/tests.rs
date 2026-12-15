use super::{RemoteEnabled, shufa, taiwan_mandarin};
use crate::{
    DefinitionOrigin, Evidence, EvidenceEntry, LexicalSources, LookupOrigin, LookupRequest,
    Provider, SourceConfig, SourceError, tests::Scratch,
};

const TAIWAN: &str = include_str!("../../tests/fixtures/taiwan-mandarin-study.json");
const SHUFA: &str = include_str!("../../tests/fixtures/shufa-study.json");

#[test]
fn taiwan_search_rejects_related_words_and_retains_reported_level() {
    let mut evidence = Evidence::new(Provider::TaiwanMandarin, "學習", LookupOrigin::Remote);
    taiwan_mandarin::project(&mut evidence, TAIWAN.as_bytes()).unwrap();
    assert_eq!(evidence.entries.len(), 1);
    let EvidenceEntry::Remote(entry) = &evidence.entries[0] else {
        panic!("expected remote evidence");
    };
    assert_eq!(entry.word, "學習");
    assert_eq!(entry.traditional.as_deref(), Some("學習"));
    assert_eq!(entry.pinyin.as_deref(), Some("xuéxí"));
    assert_eq!(entry.definition_origin, DefinitionOrigin::AiGenerated);
    assert_eq!(entry.taiwan_rank, Some(122));
    assert_eq!(entry.tocfl_level, Some(3));
    assert_eq!(entry.tocfl_level_name.as_deref(), Some("Level 1"));
    assert_eq!(entry.parts_of_speech, ["V"]);
    assert!(!evidence.truncated);
    let bytes = serde_json::to_vec(&evidence).unwrap();
    let decoded: Evidence = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&decoded).unwrap(), bytes);
}

#[test]
fn taiwan_character_metadata_survives_missing_gloss() {
    let response = r#"{"query":"行","kind":"char","characters":[{"char":"行","pinyin":"xíng","pinyin_readings":["xíng","háng"],"english":null,"taiwan_rank":42}],"words":[]}"#;
    let mut evidence = Evidence::new(Provider::TaiwanMandarin, "行", LookupOrigin::Remote);
    taiwan_mandarin::project(&mut evidence, response.as_bytes()).unwrap();
    assert_eq!(evidence.entries.len(), 1);
    let EvidenceEntry::Remote(entry) = &evidence.entries[0] else {
        panic!("expected remote evidence");
    };
    assert!(entry.definition.is_none());
    assert_eq!(entry.readings.len(), 2);
    assert_eq!(entry.readings[1].pinyin, "háng");
    assert!(entry.stable_key.is_none());
}

#[test]
fn shufa_preserves_sense_keys_scripts_and_curricula_without_audio() {
    let mut evidence = Evidence::new(Provider::Shufa, "学习", LookupOrigin::Remote);
    shufa::project(&mut evidence, SHUFA.as_bytes()).unwrap();
    assert_eq!(evidence.entries.len(), 1);
    let EvidenceEntry::Remote(entry) = &evidence.entries[0] else {
        panic!("expected remote evidence");
    };
    assert_eq!(entry.word, "学习");
    assert_eq!(entry.traditional.as_deref(), Some("學習"));
    assert_eq!(entry.pinyin.as_deref(), Some("xué xí"));
    assert_eq!(entry.definition_origin, DefinitionOrigin::CcCedictDerived);
    assert_eq!(entry.stable_key.as_deref(), Some("lex:v1:%E5%AD%A6%E4%B9%A0:xue2 xi2:base"));
    assert_eq!(entry.curricula.len(), 4);
    assert_eq!(entry.curricula[3].code, "TOCFL");
    assert_eq!(entry.curricula[3].levels[0].start, 3);
    let serialized = serde_json::to_string(&evidence).unwrap();
    assert!(!serialized.contains("audio.shufa.study"));
    assert!(!serialized.contains("attribution"));
    let response = SHUFA.replace("\"query\": \"学习\"", "\"query\": \"學習\"");
    let mut traditional = Evidence::new(Provider::Shufa, "學習", LookupOrigin::Remote);
    shufa::project(&mut traditional, response.as_bytes()).unwrap();
    assert_eq!(traditional.entries.len(), 1);
}

#[test]
fn unexpected_shapes_and_echoes_fail_without_exposing_response_values() {
    let mut taiwan = Evidence::new(Provider::TaiwanMandarin, "学习", LookupOrigin::Remote);
    assert!(matches!(taiwan_mandarin::project(&mut taiwan, TAIWAN.as_bytes()), Err(SourceError::InvalidData(_))));
    let mut shufa = Evidence::new(Provider::Shufa, "学习", LookupOrigin::Remote);
    let error = shufa::project(&mut shufa, br#"{"query":"unexpected","results":"private example"}"#).unwrap_err();
    assert_eq!(error.diagnostic_kind(), "invalid_response");
    assert!(!error.to_string().contains("private example"));
    let empty = r#"{"query":"学习","results":[]}"#;
    shufa::project(&mut shufa, empty.as_bytes()).unwrap();
    assert!(shufa.entries.is_empty());
}

#[tokio::test]
async fn settings_default_disabled_persist_independently_and_gate_remote_lookups() {
    let root = Scratch::new();
    let taiwan_path = root.path().join("taiwan.json");
    let shufa_path = root.path().join("shufa.json");
    assert!(!RemoteEnabled::load(&taiwan_path).unwrap().enabled());
    let sources = LexicalSources::new(SourceConfig {
        cache_dir: root.path().join("index"),
        kaikki_path: None,
        taiwan_mandarin_enabled: false,
        shufa_enabled: false,
    });
    for provider in [Provider::TaiwanMandarin, Provider::Shufa] {
        assert!(matches!(sources.lookup(LookupRequest { provider, query: "學習".into() }).await, Err(SourceError::Disabled)));
    }
    sources.set_remote_enabled(Provider::TaiwanMandarin, true, taiwan_path.clone()).await.unwrap();
    let status = sources.status().await.unwrap();
    assert!(status.taiwan_mandarin_enabled);
    assert!(!status.shufa_enabled);
    assert!(RemoteEnabled::load(&taiwan_path).unwrap().enabled());
    assert!(!RemoteEnabled::load(&shufa_path).unwrap().enabled());
    sources.set_remote_enabled(Provider::Shufa, true, shufa_path.clone()).await.unwrap();
    sources.set_remote_enabled(Provider::TaiwanMandarin, false, taiwan_path.clone()).await.unwrap();
    let status = sources.status().await.unwrap();
    assert!(!status.taiwan_mandarin_enabled);
    assert!(status.shufa_enabled);
    assert!(!RemoteEnabled::load(&taiwan_path).unwrap().enabled());
    assert!(RemoteEnabled::load(&shufa_path).unwrap().enabled());
    assert!(matches!(sources.lookup(LookupRequest { provider: Provider::TaiwanMandarin, query: "學習".into() }).await, Err(SourceError::Disabled)));
}
