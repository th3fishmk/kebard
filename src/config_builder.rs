use crate::Case;
use serde::Deserialize;
use std::{
    fs,
    path::{self, Path, PathBuf},
};
mod test;

#[derive(Debug, Deserialize)]
pub struct Configs {
    pub case: Case,
    pub ignore_dotfiles: bool,
    // pub ignore_gitignore: bool,
    pub recursive_mode: bool,
    // pub ignore_pattern: Vec<String>,
    // pub min_name_length: u8,
    // pub max_name_length: u8,
    // pub no_confirm: bool,
}

#[derive(Debug, Deserialize)]
struct OptionalConfigs {
    pub case: Option<String>,
    pub ignore_dotfiles: Option<bool>,
    // pub ignore_gitignore: Option<bool>,
    pub recursive_mode: Option<bool>,
    // pub ignore_pattern: Option<Vec<String>>,
    // pub min_name_length: Option<u8>,
    // pub max_name_length: Option<u8>,
    // pub no_confirm: Option<bool>,
}
impl Configs {
    pub fn get_defaults() -> Configs {
        Configs {
            case: Case::Kebab,
            ignore_dotfiles: true,
            // ignore_gitignore: false,
            recursive_mode: true,
            // ignore_pattern: vec![],
            // min_name_length: 5,
            // max_name_length: 40,
            // no_confirm: false,
        }
    }

    fn find_config_file(start: &Path) -> Option<PathBuf> {
        let abs = path::absolute(start).ok()?;
        let mut current: &Path = if abs.is_file() {
            abs.parent()?
        } else {
            abs.as_path()
        };

        loop {
            let candidate = current.join("kebard.toml");
            if candidate.is_file() {
                return Some(candidate);
            }
            current = current.parent()?;
        }
    }

    fn apply_optional_configs(mut base: Configs, opt: OptionalConfigs) -> Result<Configs, String> {
        if let Some(x) = opt.case {
            base.case = match x.as_str() {
                "kebab" => Case::Kebab,
                "snake" => Case::Snake,
                "camel" => Case::Camel,
                "pascal" => Case::Pascal,
                _ => return Err(format!("'{x}' is not a valid case option")),
            };
        }
        if let Some(x) = opt.ignore_dotfiles {
            base.ignore_dotfiles = x;
        }
        if let Some(x) = opt.recursive_mode {
            base.recursive_mode = x;
        }
        Ok(base)
    }

    pub fn search_configs(target: &Path) -> Result<Configs, String> {
        let defaults = Self::get_defaults();
        let Some(config_path) = Self::find_config_file(target) else {
            return Ok(defaults);
        };

        let content = fs::read_to_string(&config_path)
            .map_err(|e| format!("failed to read {}: {e}", config_path.display()))?;
        let opt: OptionalConfigs = toml::from_str(&content)
            .map_err(|e| format!("failed to parse {}: {e}", config_path.display()))?;

        Self::apply_optional_configs(defaults, opt)
    }
}
