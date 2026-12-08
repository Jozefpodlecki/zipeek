use super::{
    BaiduMode, BaiduSource,
    cache::{CACHE_TTL_SECONDS, CacheEnvelope, cache_path, read_cache, store_cache, unix_seconds},
    dto::RawResponse,
    projection::project_response,
};
use crate::tests::Scratch;
use crate::{BaiduEvidence, EvidenceEntry, LookupOrigin, SourceError};

fn fixture() -> RawResponse {
    RawResponse::parse(include_bytes!("../../tests/fixtures/baidu-dongji.json")).unwrap()
}

fn payload(json: &str) -> RawResponse {
    RawResponse::parse(json.as_bytes()).unwrap()
}

#[test]
fn projects_supplied_shape_without_audio_or_pos_function_confusion() {
    let evidence = project_response(&fixture(), "动机", 10, LookupOrigin::Remote).unwrap();
    let EvidenceEntry::Baidu(BaiduEvidence::BasicSense {
        parts_of_speech_zh,
        syntactic_functions_zh,
        synonyms,
        ..
    }) = &evidence.entries[0]
    else {
        panic!("expected basic sense")
    };
    assert_eq!(parts_of_speech_zh, &["名词"]);
    assert_eq!(syntactic_functions_zh, &["主语", "宾语"]);
    assert_eq!(synonyms, &["目的"]);
    assert!(
        !serde_json::to_string(&evidence)
            .unwrap()
            .contains("example.invalid")
    );
    assert!(
        project_response(&payload(r#"{"errno":3}"#), "动机", 10, LookupOrigin::Remote).is_err()
    );
    assert!(
        project_response(
            &payload(r#"{"errno":0,"data":{}}"#),
            "动机",
            10,
            LookupOrigin::Remote
        )
        .is_err()
    );
}

#[test]
fn cache_identity_ttl_and_path_safety() {
    let root = Scratch::new();
    let path = cache_path(root.path(), "../动机:？");
    assert_eq!(path.parent(), Some(root.path()));
    assert_eq!(path.file_name().unwrap().to_string_lossy().len(), 69);
    assert!(read_cache(&path, "../动机:？", 10).unwrap().is_none());
    let envelope = CacheEnvelope::new("../动机:？", 10, fixture());
    store_cache(&path, &envelope).unwrap();
    assert_eq!(
        read_cache(&path, "../动机:？", 11).unwrap().unwrap().origin,
        LookupOrigin::Cache
    );
    assert!(
        read_cache(&path, "../动机:？", 10 + CACHE_TTL_SECONDS)
            .unwrap()
            .is_none()
    );
    assert!(read_cache(&path, "other", 11).is_err());
    assert!(read_cache(&path, "../动机:？", 9).is_err());
}

#[tokio::test]
async fn permission_modes_never_fetch_when_disabled_or_cache_only() {
    let root = Scratch::new();
    let disabled = BaiduSource::new(root.path().to_path_buf(), BaiduMode::Disabled).unwrap();
    assert!(matches!(
        disabled.lookup("动机").await,
        Err(SourceError::Disabled)
    ));
    let cache_only = BaiduSource::new(root.path().to_path_buf(), BaiduMode::CacheOnly).unwrap();
    assert!(matches!(
        cache_only.lookup("动机").await,
        Err(SourceError::CacheMiss)
    ));
    store_cache(
        &cache_path(root.path(), "动机"),
        &CacheEnvelope::new("动机", unix_seconds().unwrap(), fixture()),
    )
    .unwrap();
    assert_eq!(
        cache_only.lookup("动机").await.unwrap().origin,
        LookupOrigin::Cache
    );
}

#[test]
fn typed_response_supports_documented_alternatives_and_rejects_invalid_types() {
    let raw = payload(
        r#"{"errno":0,"data":{"name":"动机","comprehensiveDefinition":[{"basicDefinition":[{"definition":"念头","cixing":"名词","grammarStruct":null,"synonyms":["目的"]}],"detailDefinition":["详细解释"]}]}}"#,
    );
    let evidence = project_response(&raw, "动机", 10, LookupOrigin::Remote).unwrap();
    let EvidenceEntry::Baidu(BaiduEvidence::BasicSense {
        parts_of_speech_zh,
        syntactic_functions_zh,
        synonyms,
        ..
    }) = &evidence.entries[0]
    else {
        panic!("expected basic sense");
    };
    assert_eq!(parts_of_speech_zh, &["名词"]);
    assert!(syntactic_functions_zh.is_empty());
    assert_eq!(synonyms, &["目的"]);
    assert!(matches!(
        &evidence.entries[1],
        EvidenceEntry::Baidu(BaiduEvidence::PronunciationDetail { .. })
    ));
    let invalid = payload(
        r#"{"errno":0,"data":{"name":"动机","comprehensiveDefinition":[{"basicDefinition":[{"definition":42}]}]}}"#,
    );
    assert!(matches!(
        project_response(&invalid, "动机", 10, LookupOrigin::Remote),
        Err(SourceError::Json(_))
    ));
}

#[test]
fn cache_retains_unprojected_response_and_fingerprint() {
    let root = Scratch::new();
    let path = cache_path(root.path(), "动机");
    let raw = fixture();
    let original = project_response(&raw, "动机", 10, LookupOrigin::Remote).unwrap();
    store_cache(&path, &CacheEnvelope::new("动机", 10, raw)).unwrap();
    let contents = std::fs::read_to_string(&path).unwrap();
    assert!(contents.contains("https://example.invalid/private"));
    let restored = read_cache(&path, "动机", 11).unwrap().unwrap();
    assert_eq!(original.source_sha256, restored.source_sha256);
    assert!(
        !serde_json::to_string(&restored)
            .unwrap()
            .contains("example.invalid")
    );
}

#[test]
fn oversized_optional_metadata_preserves_core_definition() {
    use serde::Serialize;

    #[derive(Serialize)]
    struct Fixture<'a> {
        errno: i64,
        data: Term<'a>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Term<'a> {
        name: &'static str,
        comprehensive_definition: [Group<'a>; 1],
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Group<'a> {
        basic_definition: [Sense<'a>; 1],
    }
    #[derive(Serialize)]
    struct Sense<'a> {
        definition: &'static str,
        synonyms: Vec<&'a str>,
        antonym: Vec<&'a str>,
    }
    let long = "例".repeat(512);
    let fixture = Fixture {
        errno: 0,
        data: Term {
            name: "动机",
            comprehensive_definition: [Group {
                basic_definition: [Sense {
                    definition: "推动人从事某种活动的念头。",
                    synonyms: vec![long.as_str(); 12],
                    antonym: vec![long.as_str(); 12],
                }],
            }],
        },
    };
    let raw = RawResponse::parse(&serde_json::to_vec(&fixture).unwrap()).unwrap();
    let evidence = project_response(&raw, "动机", 10, LookupOrigin::Remote).unwrap();
    assert!(evidence.truncated);
    let EvidenceEntry::Baidu(BaiduEvidence::BasicSense { definition_zh, .. }) =
        &evidence.entries[0]
    else {
        panic!("expected basic sense");
    };
    assert_eq!(definition_zh, "推动人从事某种活动的念头。");
    let bytes = serde_json::to_vec(&evidence).unwrap();
    assert!(bytes.len() <= 24 * 1024);
    let decoded: crate::Evidence = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&decoded).unwrap(), bytes);
}

#[test]
fn request_spacing_stays_within_configured_bounds() {
    use super::client::request_spacing;
    use std::time::Duration;
    for _ in 0..1000 {
        let spacing = request_spacing();
        assert!((Duration::from_secs(5)..=Duration::from_secs(10)).contains(&spacing));
    }
}

#[test]
fn retry_after_accepts_numeric_and_http_date_values() {
    use super::client::retry_after_seconds;
    use std::time::{Duration, UNIX_EPOCH};
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    assert_eq!(retry_after_seconds(None, now), 60);
    assert_eq!(retry_after_seconds(Some("1"), now), 5);
    assert_eq!(retry_after_seconds(Some("172800"), now), 172800);
    let date = httpdate::fmt_http_date(now + Duration::from_secs(120));
    assert_eq!(retry_after_seconds(Some(&date), now), 121);
    assert_eq!(retry_after_seconds(Some("invalid"), now), 60);
}
