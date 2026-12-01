pub enum LangEntry {
    None,
    Comment(String),
    Content(String, Vec<String>),
}

impl LangEntry {
    pub fn is_none(&self) -> bool {
        matches!(self, LangEntry::None)
    }

    pub fn is_comment(&self) -> bool {
        matches!(self, LangEntry::Comment(_))
    }

    pub fn is_content(&self) -> bool {
        matches!(self, LangEntry::Content(_, _))
    }
}

impl std::fmt::Display for LangEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LangEntry::None => write!(f, "None"),
            LangEntry::Comment(comment) => write!(f, "Comment: {}", comment),
            LangEntry::Content(key, value) => write!(f, "Content: {}={:?}", key, value),
        }
    }
}
