use crate::Case;
use regex::Regex;
use std::sync::LazyLock;
use std::sync::OnceLock;
mod test;

static KEBAB_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[_.]?([a-z0-9]+-)*[a-z0-9]+(\.[a-z0-9\-]+)*$").expect("Invalid kebab regex")
});

static SNAKE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[_.]?([a-z0-9]+_)*[a-z0-9]+(\.[a-z0-9_]+)*$").expect("Invalid snake regex")
});

static CAMEL_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[_.]?[a-z][a-z0-9]*([A-Z][a-z0-9]*)*(\.[a-z0-9]+)*$")
        .expect("Invalid camel regex")
});

static PASCAL_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[_.]?([A-Z][a-z0-9]*)+(\.[a-z0-9]+)*$").expect("Invalid pascal regex")
});

fn matches_preferred(target: &str, case: &Case) -> bool {
    match case {
        Case::Kebab => check_for_kebab_case(target),
        Case::Snake => check_for_snake_case(target),
        Case::Camel => check_for_camel_case(target),
        Case::Pascal => check_for_pascal_case(target),
        Case::None => false,
    }
}

pub fn check_case(target: &str, preferred: Case) -> Case {
    if matches_preferred(target, &preferred) {
        preferred
    } else {
        check_for_random_case(target)
    }
}

fn check_for_random_case(target: &str) -> Case {
    if check_for_kebab_case(target) {
        Case::Kebab
    } else if check_for_snake_case(target) {
        Case::Snake
    } else if check_for_camel_case(target) {
        Case::Camel
    } else if check_for_pascal_case(target) {
        Case::Pascal
    } else {
        Case::None
    }
}

fn check_for_kebab_case(target: &str) -> bool {
    KEBAB_REGEX.is_match(target)
}

fn check_for_snake_case(target: &str) -> bool {
    SNAKE_REGEX.is_match(target)
}

fn check_for_camel_case(target: &str) -> bool {
    CAMEL_REGEX.is_match(target)
}

fn check_for_pascal_case(target: &str) -> bool {
    PASCAL_REGEX.is_match(target)
}

fn split_leading_prefix(target: &str) -> (Option<char>, &str) {
    if target.starts_with('.') {
        (Some('.'), target.trim_start_matches('.'))
    } else if target.starts_with('_') {
        (Some('_'), target.trim_start_matches('_'))
    } else {
        (None, target)
    }
}

fn restore_leading_prefix(prefix: Option<char>, mut name: String) -> String {
    if let Some(ch) = prefix {
        name.insert(0, ch);
    }
    name
}

pub fn kebab_to_others(target: &str, target_case: &Case) -> Option<String> {
    let (prefix, body) = split_leading_prefix(target);

    let converted = match target_case {
        Case::Kebab => body.to_string(),
        Case::Snake => kebab_to_snake(body),
        Case::Camel => kebab_to_camel(body),
        Case::Pascal => kebab_to_pascal(body),
        Case::None => return None,
    };

    if converted.is_empty() || check_case(&converted, target_case.clone()) != *target_case {
        return None;
    }

    Some(restore_leading_prefix(prefix, converted))
}

fn kebab_to_snake(target: &str) -> String {
    target
        .split('.')
        .map(|part| part.trim().replace('-', "_"))
        .collect::<Vec<_>>()
        .join(".")
}

fn kebab_to_camel(target: &str) -> String {
    target
        .split('.')
        .map(|part| {
            let mut chunks = part.split('-');
            let mut out = String::new();
            if let Some(first) = chunks.next() {
                out.push_str(first);
            }
            for chunk in chunks {
                out.push_str(&capitalize_first_letter(chunk));
            }
            out
        })
        .collect::<Vec<_>>()
        .join(".")
}

fn kebab_to_pascal(target: &str) -> String {
    target
        .split('.')
        .enumerate()
        .map(|(part_index, part)| {
            part.split('-')
                .map(|chunk| {
                    if part_index == 0 {
                        capitalize_first_letter(chunk)
                    } else {
                        chunk.to_string()
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(".")
}

fn capitalize_first_letter(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut s = first.to_uppercase().to_string();
            s.push_str(chars.as_str());
            s
        }
    }
}

pub fn to_kebab(target: &str, current_case: &Case) -> Option<String> {
    let (prefix, body) = split_leading_prefix(target);

    let converted = match current_case {
        Case::Kebab => body.to_string(),
        Case::None => none_to_kebab(body),
        Case::Snake => snake_to_kebab(body),
        Case::Camel => camel_to_kebab(body),
        Case::Pascal => pascal_to_kebab(body),
    };

    if converted.is_empty() || check_case(&converted, Case::Kebab) != Case::Kebab {
        return None;
    }

    Some(restore_leading_prefix(prefix, converted))
}

fn none_to_kebab(target: &str) -> String {
    static INVALID: OnceLock<Regex> = OnceLock::new();
    static REPEATED_DELIMS: OnceLock<Regex> = OnceLock::new();
    static SPACES: OnceLock<Regex> = OnceLock::new();
    static MULTI_HYPHENS: OnceLock<Regex> = OnceLock::new();

    let invalid = INVALID.get_or_init(|| Regex::new(r"[^a-zA-Z0-9.]").expect("Invalid regex"));
    let repeated_delims =
        REPEATED_DELIMS.get_or_init(|| Regex::new(r"-{2,}|_{2,}|\.{2,}").expect("Invalid regex"));
    let spaces = SPACES.get_or_init(|| Regex::new(r"\s").expect("Invalid regex"));
    let multi_hyphens = MULTI_HYPHENS.get_or_init(|| Regex::new(r"-{2,}").expect("Invalid regex"));

    let cleaned = diacritics::remove_diacritics(target);
    let cleaned = invalid.replace_all(&cleaned, " ");
    let cleaned = repeated_delims.replace_all(&cleaned, " ");
    let cleaned = spaces.replace_all(cleaned.trim(), "-");

    let result: String = cleaned
        .split('.')
        .map(|part| {
            let piece = part.to_lowercase().replace(' ', "-");
            piece.trim_matches('-').to_string()
        })
        .collect::<Vec<_>>()
        .join(".");

    let result = result.trim_end_matches('.');
    multi_hyphens.replace_all(result, "-").into_owned()
}

fn snake_to_kebab(target: &str) -> String {
    target
        .split('.')
        .map(|part| part.trim().replace('_', "-"))
        .collect::<Vec<_>>()
        .join(".")
}

fn camel_to_kebab(target: &str) -> String {
    static SPLITTER: OnceLock<Regex> = OnceLock::new();
    let splitter =
        SPLITTER.get_or_init(|| Regex::new(r"[A-Z]?[a-z0-9]+|[A-Z]+").expect("Invalid regex"));

    target
        .split('.')
        .map(|part| {
            splitter
                .find_iter(part)
                .map(|m| m.as_str().to_lowercase())
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect::<Vec<_>>()
        .join(".")
}

fn pascal_to_kebab(target: &str) -> String {
    static SPLITTER: OnceLock<Regex> = OnceLock::new();
    let splitter =
        SPLITTER.get_or_init(|| Regex::new(r"[a-zA-Z][a-z0-9]*|[A-Z]+").expect("Invalid regex"));

    target
        .split('.')
        .map(|part| {
            splitter
                .find_iter(part)
                .map(|m| m.as_str().to_lowercase())
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect::<Vec<_>>()
        .join(".")
}
