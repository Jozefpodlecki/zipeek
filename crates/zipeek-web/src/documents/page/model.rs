use zipeek_docs::DocumentHeading;

#[derive(Clone, PartialEq, Eq)]
pub struct DocumentToc {
    pub path: String,
    pub headings: Vec<DocumentHeading>,
}

