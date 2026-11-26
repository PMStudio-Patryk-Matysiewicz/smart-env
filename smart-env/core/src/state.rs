use std::collections::HashMap;
use std::sync::OnceLock;

static ENV_FILE_VALUES: OnceLock<HashMap<String, String>> = OnceLock::new();

fn env_file_values() -> &'static HashMap<String, String> {
    ENV_FILE_VALUES.get_or_init(|| crate::env_file::read_env_file(".env"))
}

pub fn load_env_file() {
    env_file_values();
}

pub fn get_from_env_file(key: &str) -> Option<String> {
    env_file_values().get(key).cloned()
}
