use crate::collect::LangCollect;
use crate::entry::LangEntry;
use crate::formatter::Formatter;

pub fn from_string(lines: Vec<String>) -> LangCollect {
    let mut lang_collect = LangCollect::new();
    for line in lines {
        let trimmed = line.trim().to_string();
        if trimmed.is_empty() {
            lang_collect.add_entry(LangEntry::None);
            continue;
        } else if trimmed.starts_with('#') {
            lang_collect.add_entry(LangEntry::Comment(trimmed));
            continue;
        } else {
            let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
            if parts.len() == 2 {
                let key = parts[0].trim().to_string();
                let value = parts[1]
                    .trim()
                    .split('\n')
                    .map(|s| s.trim().to_string())
                    .collect();
                lang_collect.add_entry(LangEntry::Content(key, value));
                continue;
            } else {
                lang_collect.add_entry(LangEntry::None);
                continue;
            }
        }
    }
    lang_collect
}

pub enum Formatters {
    Default,
    Pretty,
    Custom(Box<dyn Formatter>),
}

impl Formatter for Formatters {
    fn format(&self, lang_entry: &LangEntry) -> String {
        match self {
            Formatters::Default => match lang_entry {
                LangEntry::None => String::new(),
                LangEntry::Comment(comment) => comment.clone(),
                LangEntry::Content(key, value) => {
                    let value_str = value.join("\n");
                    format!("{}={}", key, value_str)
                }
            },
            Formatters::Pretty => match lang_entry {
                LangEntry::None => String::new(),
                LangEntry::Comment(comment) => comment.clone(),
                LangEntry::Content(key, value) => {
                    let value_str = value.join("\n");
                    format!("{} = {}", key, value_str)
                }
            },
            Formatters::Custom(func) => func.format(lang_entry),
        }
    }
}

pub fn to_string(lang_collect: &LangCollect, formatter: &dyn Formatter) -> String {
    let mut result = String::new();
    for entry in lang_collect.entries.iter() {
        let formatted_entry = formatter.format(entry);
        if !formatted_entry.is_empty() {
            result.push_str(&formatted_entry);
            result.push('\n');
        }
    }
    result
}
