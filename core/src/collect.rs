use crate::entry::LangEntry;

pub struct LangCollect {
    pub entries: Vec<LangEntry>,
}

impl LangCollect {
    pub fn new() -> Self {
        LangCollect {
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: LangEntry) {
        self.entries.push(entry);
    }

    pub fn find(&self, key: &str) -> Option<&LangEntry> {
        self.entries.iter().find(|entry| {
            if let LangEntry::Content(entry_key, _) = entry {
                entry_key == key
            } else {
                false
            }
        })
    }

    pub fn update(&mut self, key: &str, new_value: Vec<String>) -> bool {
        for entry in &mut self.entries {
            if let LangEntry::Content(entry_key, entry_value) = entry {
                if entry_key == key {
                    *entry_value = new_value;
                    return true;
                }
            }
        }
        false
    }

    pub fn merge(&mut self, other: &LangCollect) {
        for entry in &other.entries {
            match entry {
                LangEntry::Content(key, value) => {
                    if !self.update(key, value.clone()) {
                        self.add_entry(LangEntry::Content(key.clone(), value.clone()));
                    }
                }
                _ => {}
            }
        }
    }
}
