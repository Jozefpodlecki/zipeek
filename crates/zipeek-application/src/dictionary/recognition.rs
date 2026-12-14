#[derive(Clone, PartialEq)]
pub struct RecognitionHit {
    pub candidate: String,
    pub dictionary: Option<DictionaryMatch>,
}

#[derive(Clone, PartialEq)]
pub struct DictionaryMatch {
    pub id: i32,
    pub pinyin: String,
    pub english: String,
}

