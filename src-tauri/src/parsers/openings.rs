const OPENINGS_URL_PREFIX: &str = "openings/";

/// Extracts the opening name from a Chess.com `eco` url.
///
/// The name is what follows `openings/`, cut before the first move suffix (`-4...Nxe4`, `-2.Nc3`).
/// `https://www.chess.com/openings/Vienna-Game-2...d6-3.Bc4-Nf6` gives `Vienna-Game`.
pub fn opening_name_from_eco_url(eco_url: &str) -> Option<String> {
    let after_prefix_index = eco_url.find(OPENINGS_URL_PREFIX)? + OPENINGS_URL_PREFIX.len();
    let slug = &eco_url[after_prefix_index..];
    let name = match move_suffix_index(slug) {
        Some(suffix_index) => &slug[..suffix_index],
        None => slug,
    };
    (!name.is_empty()).then(|| name.to_string())
}

/// Index where the moves part of the slug starts: the first `...` (`Caro-Kann-Defense...3.d3-dxe4`)
/// or the first `-` followed by a move number and a dot (`-4.`).
fn move_suffix_index(slug: &str) -> Option<usize> {
    let move_number_index = slug
        .match_indices('-')
        .map(|(dash_index, _)| dash_index)
        .find(|&dash_index| {
            let after_dash = &slug[dash_index + 1..];
            let digits_count = after_dash
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .count();
            digits_count > 0 && after_dash[digits_count..].starts_with('.')
        });
    let ellipsis_index = slug.find("...");
    match (move_number_index, ellipsis_index) {
        (Some(first), Some(second)) => Some(first.min(second)),
        (first, second) => first.or(second),
    }
}
