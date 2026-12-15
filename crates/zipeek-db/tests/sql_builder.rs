use serde_json::json;
use zipeek_db::dictionary::LexicalEntries;
use zipeek_db::learning::queries::{AuditEntity, LearningQuery, PAGE_SIZE};
use zipeek_db::{SelectQuery, SqlFragment};

#[test]
fn count_and_page_share_filters_but_not_ranking_parameters() {
    let mut query = SelectQuery::from("entries AS e");
    query.join(SqlFragment::new(
        "LEFT JOIN scores AS s ON s.id = e.id AND s.term = ?",
        [json!("search")],
    ));
    query.filter(SqlFragment::any([
        SqlFragment::new("e.hanzi = ?", [json!("你")]),
        SqlFragment::new("e.english = ?", [json!("you")]),
    ]));
    query.filter(SqlFragment::membership(
        "e.id IN ",
        "",
        [json!(1), json!(2)],
    ));
    query.order_by(SqlFragment::new(
        "CASE WHEN e.hanzi = ? THEN 0 ELSE 1 END",
        [json!("你")],
    ));
    query.order_by(SqlFragment::new("e.id ASC", []));
    query.paginate(20, 40);

    let count = query.count();
    let page = query.select("e.*");
    assert_eq!(
        count.parameters,
        vec![
            json!("search"),
            json!("你"),
            json!("you"),
            json!(1),
            json!(2)
        ]
    );
    assert_eq!(
        page.parameters,
        vec![
            json!("search"),
            json!("你"),
            json!("you"),
            json!(1),
            json!(2),
            json!("你"),
            json!(20),
            json!(40)
        ]
    );
    assert!(!count.sql.contains("ORDER BY"));
    assert!(!count.sql.contains("LIMIT"));
    assert!(page.sql.contains("ORDER BY CASE"));
    assert!(page.sql.ends_with("LIMIT ? OFFSET ?"));
    assert_eq!(count.sql.matches('?').count(), count.parameters.len());
    assert_eq!(page.sql.matches('?').count(), page.parameters.len());
}

#[test]
fn empty_membership_is_false() {
    let mut query = SelectQuery::from("entries");
    query.filter(SqlFragment::membership("id IN ", "", []));
    let statement = query.count();
    assert_eq!(
        statement.sql,
        "SELECT CAST(count(*) AS UINTEGER) AS count\nFROM entries\nWHERE FALSE"
    );
    assert!(statement.parameters.is_empty());
}

#[test]
fn typed_columns_bind_values_and_keep_empty_exclusion_neutral() {
    let mut query = SelectQuery::from_table(LexicalEntries::TABLE);
    query.filter(LexicalEntries::HSK3_LEVEL.between(json!(2), json!(4)));
    query.filter(LexicalEntries::ID.not_in_values([json!(7), json!(9)]));
    query.order_by(LexicalEntries::ID.asc());
    query.paginate(20, 40);
    let statement = query.select("*");
    assert_eq!(
        statement.sql,
        "SELECT *\nFROM lexical_entry_proficiency_projection\nWHERE hsk3_level BETWEEN ? AND ?\n  AND id NOT IN (?, ?)\nORDER BY id ASC\nLIMIT ? OFFSET ?"
    );
    assert_eq!(
        statement.parameters,
        vec![json!(2), json!(4), json!(7), json!(9), json!(20), json!(40)]
    );

    let mut empty = SelectQuery::from_table(LexicalEntries::TABLE);
    empty.filter(LexicalEntries::ID.not_in_values([]));
    assert!(empty.select("*").sql.ends_with("WHERE TRUE"));
    assert!(empty.select("*").parameters.is_empty());
}

#[test]
fn verification_queries_use_bounded_parent_groups_and_keyset_pages() {
    for (entity, limit) in [
        (AuditEntity::Events, 4),
        (AuditEntity::Attempts, PAGE_SIZE),
        (AuditEntity::Observations, PAGE_SIZE),
        (AuditEntity::Games, PAGE_SIZE),
        (AuditEntity::StudySets, PAGE_SIZE),
    ] {
        let plan = LearningQuery::VerificationRows {
            entity,
            event_ids: vec!["parent-a".into(), "parent-b".into()],
            after: Some("previous-key".into()),
        }
        .plan()
        .expect("valid bounded verification query");
        assert_eq!(
            plan.parameters,
            vec![json!("parent-a"), json!("parent-b"), json!("previous-key")]
        );
        assert_eq!(plan.sql.matches('?').count(), plan.parameters.len());
        assert!(plan.sql.contains("WHERE event_id IN (?,?)"));
        assert!(plan.sql.contains(&format!(
            "AND {} > ? ORDER BY {} LIMIT {limit}",
            entity.key(),
            entity.key()
        )));
        assert!(!plan.sql.contains("reporting_period"));
    }
    for (entity, event_ids) in [
        (AuditEntity::Recognition, vec!["parent".into()]),
        (AuditEntity::Events, vec![]),
        (AuditEntity::Events, vec!["parent".into(); 17]),
        (AuditEntity::Events, vec![String::new()]),
        (AuditEntity::Events, vec!["a".repeat(161)]),
    ] {
        assert!(
            LearningQuery::VerificationRows {
                entity,
                event_ids,
                after: None
            }
            .plan()
            .is_err()
        );
    }
    let counts = LearningQuery::VerificationCounts
        .plan()
        .expect("global counts query");
    assert!(counts.parameters.is_empty());
    for table in [
        "learning_events",
        "learning_attempts",
        "learning_observations",
        "learning_games",
        "learning_study_sets",
    ] {
        assert!(counts.sql.contains(table));
    }
}
