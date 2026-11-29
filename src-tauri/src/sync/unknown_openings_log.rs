use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use crate::error::AppError;
use crate::parsers::games::ParsedGame;

const LOG_FILE_NAME: &str = "unknown_openings.log";
const LOG_SEPARATOR: &str = " | ";

/// Appends the openings missing from the `Opening` enum to `unknown_openings.log` (one line `name | game url`
/// per distinct name) so they can be added to the enum later. Those games are saved as `Opening::Undefined`.
pub fn log_unknown_openings(data_dir: &Path, games: &[ParsedGame]) -> Result<(), AppError> {
    let log_path = data_dir.join(LOG_FILE_NAME);
    let mut known_content = fs::read_to_string(&log_path).unwrap_or_default();
    let mut log_file = None;

    for (opening_name, game_url) in games
        .iter()
        .filter_map(|game| game.unknown_opening.as_ref())
    {
        let line_start = format!("{opening_name}{LOG_SEPARATOR}");
        if known_content
            .lines()
            .any(|line| line.starts_with(&line_start))
        {
            continue;
        }
        let line = format!("{line_start}{game_url}\n");
        let file = match log_file.as_mut() {
            Some(file) => file,
            None => log_file.insert(
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&log_path)?,
            ),
        };
        file.write_all(line.as_bytes())?;
        known_content.push_str(&line);
        println!("[chess.com] opening not in the Opening enum: {opening_name} ({game_url})");
    }
    Ok(())
}
