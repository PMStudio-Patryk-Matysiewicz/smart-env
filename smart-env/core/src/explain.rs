use crate::state::get_from_env_file;
use std::collections::BTreeSet;
use crate::ConfigBuilder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    System,
    EnvFile,
    Missing,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Explanation {
    pub key: String,
    pub value: Option<String>,
    pub source: Source,
}

impl std::fmt::Debug for Explanation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Explanation")
            .field("key", &self.key)
            .field("value", &self.value.as_ref().map(|_| "***"))
            .field("source", &self.source)
            .finish()
    }
}

pub fn explain(key: &str) -> Explanation {
    if let Ok(val) = std::env::var(key) {
        return Explanation {
            key: key.to_string(),
            value: Some(val),
            source: Source::System,
        };
    }

    if let Some(val) = get_from_env_file(key) {
        return Explanation {
            key: key.to_string(),
            value: Some(val),
            source: Source::EnvFile,
        };
    }

    Explanation {
        key: key.to_string(),
        value: None,
        source: Source::Missing,
    }
}

pub fn explain_all() -> Vec<Explanation> {
    let mut keys = BTreeSet::new();
    keys.extend(std::env::vars().map(|(k, _)| k));

    let env_store = ConfigBuilder::new()
        .load_env_file(".env")
        .build();
    
    keys.extend(env_store.iter().map(|(k, _)| k.clone()));
    keys.into_iter().map(|key| explain(&key)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explain_finds_env_file_without_init() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".env"), "SE_EXPLAIN_TEST=from-file\n").unwrap();
        std::env::set_current_dir(dir.path()).unwrap();

        let e = explain("SE_EXPLAIN_TEST");
        assert_eq!(e.source, Source::EnvFile);
    }

    #[test]
    fn explanation_debug_hides_the_value() {
        let e = Explanation {
            key: "K".into(),
            value: Some("hunter2".into()),
            source: Source::System,
        };
        assert!(!format!("{e:?}").contains("hunter2"));
    }    
}