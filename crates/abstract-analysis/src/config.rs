use serde::{Deserialize, Serialize};

/// The settings of a measurement, as `abstract-analysis.toml` holds them.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Files to leave out of every metric, in `.gitignore` syntax relative to
    /// the directory that is measured.
    pub exclude: Vec<String>,
    /// Whether the parse errors that are known to change no value are accepted.
    pub known_exceptions: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            exclude: Vec::new(),
            known_exceptions: true,
        }
    }
}
