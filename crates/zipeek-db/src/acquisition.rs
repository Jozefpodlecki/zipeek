pub use zipeek_core::material::{MaterialAcquisition, MaterialSetId};

pub const INITIALIZE: &str = r#"
CREATE TABLE IF NOT EXISTS material_acquisitions (
    set_id VARCHAR PRIMARY KEY CHECK (
        regexp_full_match(set_id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(set_id) <= 96
    )
);
"#;

pub const READ: &str = "SELECT set_id FROM material_acquisitions ORDER BY set_id";
pub const ACQUIRE: &str =
    "INSERT INTO material_acquisitions (set_id) VALUES (?) ON CONFLICT (set_id) DO NOTHING";
pub const FIND: &str = "SELECT set_id FROM material_acquisitions WHERE set_id = ?";

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AcquisitionOperation {
    List,
    Acquire { set_id: MaterialSetId },
}

impl AcquisitionOperation {
    pub fn requested_set(&self) -> Option<&MaterialSetId> {
        match self {
            Self::List => None,
            Self::Acquire { set_id } => Some(set_id),
        }
    }
}
