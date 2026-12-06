use crate::Case;
use serde::Deserialize;
use std::{
    fs,
    path::{self, Path, PathBuf},
};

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

    // pub fn search_configs(target: &Path) -> Configs {
    //     println!("Looking configs");
    //     let name = "kebard.toml";
    //     let target = path::absolute(target).expect("Failed to get target path.");
    //     let mut target = target.as_path();

    //     let mut full_path = Path::join(target, name);
    //     let mut exist =
    //         fs::exists(&full_path).expect("Cant verify the existence of the given path.");
    //     // println!("Looking for {:?}", full_path);

    //     while !exist {
    //         // print!("{:?} did not exist, looking on:", full_path);
    //         if let Some(parent) = target.parent() {
    //             target = parent;
    //             println!("{parent:?}");
    //             full_path = Path::join(parent, name);
    //             exist =
    //                 fs::exists(&full_path).expect("Cant verify the existence of the given path.")
    //         } else {
    //             println!("We have reached the root dir!");
    //             break;
    //         }
    //     }
    //     let mut defaults = Self::get_defaults();
    //     if exist {
    //         println!("Using custom configs!");
    //         let content = fs::read_to_string(full_path).expect("Failed to read document");
    //         let new_configs: OptionalConfigs =
    //             toml::from_str(&content).expect("failed to parse kebard.toml");

    //         if let Some(x) = new_configs.case {
    //             match x.as_str() {
    //                 "kebab" => defaults.case = Case::Kebab,
    //                 "snake" => defaults.case = Case::Snake,
    //                 "camel" => defaults.case = Case::Camel,
    //                 "pascal" => defaults.case = Case::Pascal,
    //                 _ => panic!("Error reading configurations: {x} is not a valid option"),
    //             }
    //         }
    //         if let Some(x) = new_configs.ignore_dotfiles {
    //             defaults.ignore_dotfiles = x;
    //         }
    //         if let Some(x) = new_configs.recursive_mode {
    //             defaults.recursive_mode = x;
    //         }
    //     }
    //     defaults
    // }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write_config(dir: &Path, content: &str) {
        fs::write(dir.join("kebard.toml"), content).expect("Failed to write test kebard.toml");
    }

    fn assert_matches_defaults(actual: &Configs, defaults: &Configs) {
        assert_eq!(actual.case, defaults.case);
        assert_eq!(actual.ignore_dotfiles, defaults.ignore_dotfiles);
        assert_eq!(actual.recursive_mode, defaults.recursive_mode);
    }

    #[test]
    fn returns_defaults_when_no_config_exists() {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let nested = temp.path().join("a/b/c");
        fs::create_dir_all(&nested).expect("Failed to create nested dirs");

        let configs = Configs::search_configs(&nested).unwrap();
        let defaults = Configs::get_defaults();

        assert_matches_defaults(&configs, &defaults);
    }

    #[test]
    fn finds_config_in_ancestor_directory_and_applies_overrides() {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let nested = temp.path().join("src/commands");
        fs::create_dir_all(&nested).expect("Failed to create nested dirs");

        write_config(
            temp.path(),
            r#"
            case = "snake"
            ignore_dotfiles = false
            recursive_mode = true
            "#,
        );

        let configs = Configs::search_configs(&nested).unwrap();

        assert_eq!(configs.case, Case::Snake);
        assert!(!configs.ignore_dotfiles);
        assert!(configs.recursive_mode);
    }

    #[test]
    fn preserves_defaults_for_omitted_optional_fields() {
        let temp = TempDir::new().expect("Failed to create temp dir");
        let defaults = Configs::get_defaults();

        write_config(
            temp.path(),
            r#"
            case = "pascal"
            "#,
        );

        let configs = Configs::search_configs(temp.path()).unwrap();

        assert_eq!(configs.case, Case::Pascal);
        assert_eq!(configs.ignore_dotfiles, defaults.ignore_dotfiles);
        assert_eq!(configs.recursive_mode, defaults.recursive_mode);
    }

    #[test]
    fn supports_all_valid_case_options() {
        let cases = [
            ("kebab", Case::Kebab),
            ("snake", Case::Snake),
            ("camel", Case::Camel),
            ("pascal", Case::Pascal),
        ];

        for (raw, expected) in cases {
            let temp = TempDir::new().expect("Failed to create temp dir");
            write_config(temp.path(), &format!(r#"case = "{raw}""#));

            let configs = Configs::search_configs(temp.path()).unwrap();
            assert_eq!(configs.case, expected);
        }
    }

    #[test]
    fn returns_err_on_invalid_case_option() {
        let temp = TempDir::new().expect("Failed to create temp dir");
        write_config(
            temp.path(),
            r#"
            case = "screaming_snake"
            "#,
        );

        let err = Configs::search_configs(temp.path()).unwrap_err();
        assert!(
            err.contains("not a valid case option"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn returns_err_on_wrong_field_type() {
        let temp = TempDir::new().expect("Failed to create temp dir");
        write_config(
            temp.path(),
            r#"
            ignore_dotfiles = "not_a_bool"
            "#,
        );

        let err = Configs::search_configs(temp.path()).unwrap_err();
        assert!(err.contains("failed to parse"), "unexpected error: {err}");
    }
}
