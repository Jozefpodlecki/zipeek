use serde::Deserialize;
use thiserror::Error;
use zipeek_core::material::*;

pub const REGIONS: &str =
    "SELECT id, title, display_order FROM world_regions ORDER BY display_order, id";
pub const INVENTORY: &str = r#"
SELECT f.id, f.region_id, f.title, f.display_order, count(a.set_id)::UINTEGER AS set_count
FROM world_features f
LEFT JOIN world_feature_sets a
    ON a.feature_id = f.id
GROUP BY f.id, f.region_id, f.title, f.display_order
ORDER BY f.region_id, f.display_order, f.id
"#;
pub const FEATURE: &str = r#"
SELECT f.id, f.region_id, f.title, f.display_order, count(a.set_id)::UINTEGER AS set_count
FROM world_features f
LEFT JOIN world_feature_sets a
    ON a.feature_id = f.id
WHERE f.id = ?
GROUP BY f.id, f.region_id, f.title, f.display_order
"#;

pub const MEMBERSHIP: &str = r#"
SELECT set_id, kind, position, material_id FROM material_membership
"#;

pub const PROGRESS_MANIFEST: &str = r#"
SELECT set_id, total_items, membership_fingerprint FROM material_progress_manifest ORDER BY set_id
"#;

pub const PROGRESS_AFFECTED_SETS: &str = r#"
WITH dirty AS (
    SELECT split_part(value, '|', 1) AS domain, split_part(value, '|', 2) AS item_id
    FROM unnest(string_split(?, ',')) AS packed(value)
)
SELECT DISTINCT m.set_id FROM material_membership m
JOIN dirty d ON d.domain = m.domain AND d.item_id = m.material_id
ORDER BY m.set_id
"#;

pub const PROGRESS_MEMBERS: &str = r#"
SELECT set_id, domain, material_id AS item_id FROM material_membership
WHERE set_id IN (SELECT unnest(string_split(?, ',')))
ORDER BY set_id, domain, item_id LIMIT ? OFFSET ?
"#;

pub const PROGRESS_LEARNED_COUNTS: &str = r#"
WITH learned AS (
    SELECT split_part(value, '|', 1) AS domain, split_part(value, '|', 2) AS item_id
    FROM unnest(string_split(?, ',')) AS packed(value)
)
SELECT m.set_id, count(*)::UINTEGER AS learned_items FROM material_membership m
JOIN learned l ON l.domain = m.domain AND l.item_id = m.material_id
WHERE m.set_id IN (SELECT unnest(string_split(?, ',')))
GROUP BY m.set_id ORDER BY m.set_id
"#;

pub const EMPTY_SETS: &str = r#"
SELECT count(*) FROM material_sets s
WHERE NOT EXISTS (SELECT 1 FROM material_members m WHERE m.set_id = s.id)
"#;

pub const FEATURE_SET_PAGE: &str = r#"
SELECT s.id, s.kind, s.title, s.description, p.total_items AS member_count
FROM world_feature_sets a
JOIN material_sets s ON s.id = a.set_id
JOIN material_progress_manifest p ON p.set_id = s.id
WHERE a.feature_id = ?
ORDER BY a.display_order, s.id
LIMIT ? OFFSET ?
"#;

pub const ACQUIRED_SETS: &str = r#"
SELECT s.id, s.kind, s.title, s.description, p.total_items AS member_count
FROM material_sets s
JOIN material_progress_manifest p ON p.set_id = s.id
WHERE s.id IN (SELECT unnest(string_split(?, ',')))
ORDER BY s.display_order, s.id
"#;

pub const MATERIAL_SET: &str = r#"
SELECT s.id, s.kind, s.title, s.description, p.total_items AS member_count
FROM material_sets s
JOIN material_progress_manifest p ON p.set_id = s.id
WHERE s.id = ?
"#;

pub fn sets_query(for_feature: bool) -> String {
    let association = if for_feature {
        "JOIN world_feature_sets a ON a.set_id = s.id WHERE a.feature_id = ?"
    } else {
        ""
    };
    let order = if for_feature {
        "a.display_order, s.id"
    } else {
        "s.display_order, s.id"
    };
    format!(
        r#"
SELECT s.id, s.kind, s.title, s.description,
    (SELECT count(*)::UINTEGER FROM ({MEMBERSHIP}) m WHERE m.set_id = s.id) AS member_count
FROM material_sets s
{association}
ORDER BY {order}
"#
    )
}

pub fn members_query() -> String {
    format!(
        "SELECT kind, position, material_id FROM ({MEMBERSHIP}) m WHERE set_id = ? ORDER BY position LIMIT ? OFFSET ?"
    )
}

const PREVIEW_ROWS: &str = r#"
WITH selected_set AS (SELECT ? AS id), previews AS (
    SELECT m.set_id, m.kind, m.position, CAST(lt.entry_id AS VARCHAR) AS material_id,
        e.simplified AS label, e.pinyin AS pronunciation,
        coalesce((SELECT string_agg(g.gloss, '; ' ORDER BY s.sense_order, g.gloss_order)
            FROM lexical_senses s JOIN lexical_glosses g ON g.sense_id = s.id
            WHERE s.entry_id = e.id), '') AS explanation,
        '' AS example, '' AS translation
    FROM material_members m
    JOIN lexical_entry_targets lt
        ON lt.target_type = m.target_type AND lt.item_id = m.item_id
    JOIN selected_set selected ON selected.id = m.set_id
    JOIN lexical_entries e
        ON e.id = lt.entry_id
    UNION ALL
    SELECT m.set_id, m.kind, m.position, CAST(lt.pattern_id AS VARCHAR), p.label,
        coalesce((SELECT n.text FROM grammar_pattern_notations n WHERE n.pattern_id = p.id ORDER BY n.ordinal, n.system_code LIMIT 1), ''),
        p.explanation, coalesce(t.example_text, ''),
        coalesce((SELECT tr.text FROM grammar_example_translations tr WHERE tr.example_id = t.id ORDER BY tr.ordinal, tr.language_code LIMIT 1), '')
    FROM material_members m
    JOIN grammar_construction_targets lt
        ON lt.target_type = m.target_type AND lt.item_id = m.item_id
    JOIN selected_set selected ON selected.id = m.set_id
    JOIN grammar_patterns p
        ON p.id = lt.pattern_id
    LEFT JOIN grammar_teaching t
        ON t.id = (SELECT min(g.id) FROM grammar_teaching g WHERE g.pattern_id = p.id)
    UNION ALL
    SELECT m.set_id, m.kind, m.position, lt.unit_id, coalesce(written.text, lt.unit_id),
        coalesce((SELECT string_agg(r.pinyin_numeric, ' · ' ORDER BY r.pinyin_numeric) FROM character_readings r WHERE r.character = lt.unit_id), ''),
        coalesce((SELECT CAST(min(c.stroke_count) AS VARCHAR) || ' strokes' FROM graphic_stroke_counts c WHERE c.unit_id = lt.unit_id), ''), '', ''
    FROM material_members m
    JOIN graphic_unit_targets lt
        ON lt.target_type = m.target_type AND lt.item_id = m.item_id
    JOIN selected_set selected ON selected.id = m.set_id
    LEFT JOIN graphic_unit_representations written ON written.unit_id = lt.unit_id AND written.ordinal = 1
    UNION ALL
    SELECT m.set_id, m.kind, m.position, CAST(lt.category_id AS VARCHAR), r.label, '', (CASE WHEN scheme.code = 'kangxi' THEN 'Kangxi radical' ELSE scheme.label END) || ' ' || r.category_key,
        coalesce((SELECT string_agg(DISTINCT u.text, ' · ' ORDER BY u.text) FROM graphic_index_category_forms f JOIN graphic_unit_representations u ON u.unit_id = f.representation_unit_id AND u.ordinal = 1 WHERE f.category_id = r.id), ''), ''
    FROM material_members m
    JOIN graphic_index_category_targets lt
        ON lt.target_type = m.target_type AND lt.item_id = m.item_id
    JOIN selected_set selected ON selected.id = m.set_id
    JOIN graphic_index_categories r
        ON r.id = lt.category_id
    JOIN graphic_indexing_schemes scheme ON scheme.code = r.scheme_code
    UNION ALL
    SELECT m.set_id, m.kind, m.position, m.item_id, p.title, '', p.explanation,
        coalesce((SELECT string_agg(x.example_text || ' — ' || x.explanation, chr(10) ORDER BY x.position)
            FROM pinyin_examples x WHERE x.item_id = p.id), ''), ''
    FROM material_members m
    JOIN pronunciation_lesson_targets lt
        ON lt.target_type = m.target_type AND lt.item_id = m.item_id
    JOIN selected_set selected ON selected.id = m.set_id
    JOIN pinyin_items p
        ON p.id = lt.pronunciation_item_id
)
SELECT kind, position, material_id, label, pronunciation, explanation, example, translation
FROM previews
WHERE true
"#;

pub fn preview_query(filtered: bool) -> String {
    let filter = if filtered {
        "AND contains(lower(concat_ws(' ', label, pronunciation, explanation, example, translation)), lower(?))"
    } else {
        ""
    };
    format!("{PREVIEW_ROWS} {filter} ORDER BY position LIMIT ? OFFSET ?")
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MembershipRow {
    pub kind: AcquisitionKind,
    pub position: u32,
    pub material_id: String,
}

#[derive(Debug, Error)]
#[error("Invalid typed material membership")]
pub struct InvalidMembership;

impl MembershipRow {
    pub fn material(&self) -> Result<AcquirableMaterial, InvalidMembership> {
        Ok(match self.kind {
            AcquisitionKind::Vocabulary => {
                AcquirableMaterial::Vocabulary(crate_word_id(&self.material_id)?)
            }
            AcquisitionKind::Grammar => AcquirableMaterial::Grammar(
                self.material_id.parse().map_err(|_| InvalidMembership)?,
            ),
            AcquisitionKind::Character => AcquirableMaterial::Character(
                self.material_id.parse().map_err(|_| InvalidMembership)?,
            ),
            AcquisitionKind::Radical => {
                let number = self.material_id.parse().map_err(|_| InvalidMembership)?;
                if !(1..=214).contains(&number) {
                    return Err(InvalidMembership);
                }
                AcquirableMaterial::Radical(number)
            }
            AcquisitionKind::Pinyin => {
                AcquirableMaterial::Pinyin(self.material_id.parse().map_err(|_| InvalidMembership)?)
            }
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MaterialPreview {
    #[serde(flatten)]
    pub membership: MembershipRow,
    pub label: String,
    pub pronunciation: String,
    pub explanation: String,
    pub example: String,
    pub translation: String,
}

fn crate_word_id(value: &str) -> Result<zipeek_core::WordId, InvalidMembership> {
    let value = value.parse::<i64>().map_err(|_| InvalidMembership)?;
    value.try_into().map_err(|_| InvalidMembership)
}
