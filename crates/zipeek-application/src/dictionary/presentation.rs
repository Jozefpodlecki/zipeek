#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenFormDescriptor {
    pub text: String,
    pub language_tag: String,
}

impl WrittenFormDescriptor {
    pub fn new(text: impl Into<String>, language_tag: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            language_tag: language_tag.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProficiencyDescriptor {
    pub framework: String,
    pub level: String,
}

impl ProficiencyDescriptor {
    pub fn label(&self) -> String {
        format!("{} · {}", self.framework, self.level)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexicalEntryDescriptor {
    pub primary_form: WrittenFormDescriptor,
    pub alternative_form: Option<WrittenFormDescriptor>,
    pub pronunciation: Option<String>,
    pub meaning: Option<String>,
    pub entry_type: Option<String>,
    pub expression_subtype: Option<String>,
    pub parts_of_speech: Vec<String>,
    pub proficiency: Vec<ProficiencyDescriptor>,
}
