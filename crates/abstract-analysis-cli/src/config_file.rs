//! Reads the config from its file.

use std::{error::Error, fs, io::ErrorKind, path::Path};

use abstract_analysis::Config;

const NAME: &str = "abstract-analysis.toml";

/// The config in `file`, or else in `abstract-analysis.toml` in `directory`.
/// With neither, the defaults.
pub(crate) fn read(directory: &Path, file: Option<&Path>) -> Result<Config, Box<dyn Error>> {
    let default = directory.join(NAME);
    let path = file.unwrap_or(&default);
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        // `NotADirectory` leaves the measurement to reject `directory`.
        Err(error)
            if file.is_none()
                && matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) =>
        {
            return Ok(Config::default());
        }
        Err(error) => return Err(format!("cannot read {}: {error}", path.display()).into()),
    };
    toml::from_str(&text)
        .map_err(|error| format!("invalid config {}: {error}", path.display()).into())
}
