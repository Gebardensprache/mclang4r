use crate::collect::LangCollect;
use crate::entry::LangEntry;
use fastsnbt::error::Error;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum Value {
    String(String),
    List(Vec<String>),
}

impl Value {
    pub fn new(value: Vec<String>) -> Self {
        if value.len() == 1 {
            Value::String(value[0].clone())
        } else {
            Value::List(value)
        }
    }

    pub fn to_vec(&self) -> Vec<String> {
        match self {
            Value::String(s) => vec![s.clone()],
            Value::List(list) => list.clone(),
        }
    }
}

pub fn from_str(str: &str) -> Result<LangCollect, Error> {
    let mut lang_collect = LangCollect::new();
    let map: HashMap<String, Value> = fastsnbt::from_str(str)?;
    for (key, value) in map.iter() {
        lang_collect.add_entry(LangEntry::Content(key.clone(), value.to_vec()));
    }
    Ok(lang_collect)
}

pub fn to_string(lang_collect: &LangCollect) -> Result<String, Error> {
    let mut map: HashMap<String, Value> = HashMap::new();
    for entry in lang_collect.entries.iter() {
        if let LangEntry::Content(key, value) = entry {
            map.insert(key.clone(), Value::new(value.to_vec()));
        }
    }
    fastsnbt::to_string(&map)
}
