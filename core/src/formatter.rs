use crate::entry::LangEntry;

pub trait Formatter {
    fn format(&self, entry: &LangEntry) -> String;
}

impl LangEntry {
    pub fn format(&self, formatter: &dyn Formatter) -> String {
        formatter.format(self)
    }
}
