use crate::collect::LangCollect;
use crate::entry::LangEntry;
use serde_json::Error;
use std::collections::HashMap;

/// Unsupport: NONE & COMMENTS!
pub fn from_str(str: &str) -> Result<LangCollect, Error> {
    let mut lang_collect = LangCollect::new();
    let map: HashMap<String, String> = serde_json::from_str(str)?;
    for (key, value) in map.iter() {
        lang_collect.add_entry(LangEntry::Content(
            key.clone(),
            value.split('\n').map(|s| s.to_string()).collect(),
        ));
    }
    Ok(lang_collect)
}

pub fn to_string(lang_collect: &LangCollect) -> Result<String, Error> {
    let mut map: HashMap<String, String> = HashMap::new();
    for entry in lang_collect.entries.iter() {
        if let LangEntry::Content(key, value) = entry {
            map.insert(key.clone(), value.join("\n"));
        }
    }
    serde_json::to_string(&map)
}
