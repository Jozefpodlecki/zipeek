use zipeek_exercises::cloud_match::CloudPair;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CloudPoolKey {
    pub source: String,
    pub standard: u8,
    pub level: u8,
    pub word_ids: Vec<i32>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CloudPoolResult {
    pub key: CloudPoolKey,
    pub result: Result<Vec<CloudPair>, String>,
}

pub(crate) fn current_result<'a>(
    current: &CloudPoolKey,
    loaded: &'a Option<CloudPoolResult>,
) -> Option<&'a Result<Vec<CloudPair>, String>> {
    loaded
        .as_ref()
        .filter(|loaded| loaded.key == *current)
        .map(|loaded| &loaded.result)
}

