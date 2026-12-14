#[cfg(test)]
mod tests {
    use crate::{Case, config_builder::Configs};

    use std::{fs, path::Path};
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
