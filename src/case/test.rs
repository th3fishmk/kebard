#[cfg(test)]
mod tests {
    use crate::{
        Case,
        case::{
            capitalize_first_letter, check_case, check_for_camel_case, check_for_kebab_case,
            check_for_pascal_case, check_for_snake_case, kebab_to_others, to_kebab,
        },
    };

    #[test]
    fn convert() {
        let name = [
            ("kebab-name", Case::Kebab),
            ("snake_name", Case::Snake),
            ("camelName", Case::Camel),
            ("PascalName", Case::Pascal),
            ("no convention Name", Case::None),
        ];
        let converted = name.map(|(f, g)| to_kebab(f, &g));

        for conversion in converted {
            let convert = conversion.unwrap();
            assert!(check_for_kebab_case(&convert));
        }
    }

    #[test]
    fn uppercase_first_char() {
        assert_eq!("Hello", capitalize_first_letter("hello"))
    }

    fn kebab_names() -> Vec<&'static str> {
        let names = vec![
            "main.js",
            ".main.js",
            "app-config.json",
            "user-profile.png",
            "get-sorted-data.ts",
            "item-123-count.txt",
            "v1-api-routes.go",
            "_main.js",
            "_app-config.json",
            "_user-profile.png",
            "_get-sorted-data.ts",
            "_item-123-count.txt",
            "_archive.tar.gz",
            "projects",
            ".projects",
            "app-config",
            "user-profile",
            "get-sorted-data",
            "item-123-count",
            "v1-api-routes",
            "_projects",
            "_app-config",
            "_user-profile",
            "_get-sorted-data",
            "_item-123-count",
            "_archive-data",
        ];
        names
    }
    fn snake_names() -> Vec<&'static str> {
        let names = vec![
            // "main.js", // this defaults to kebab
            // ".main.js", // this defaults to kebab
            "app_config.json",
            "user_profile.png",
            "get_sorted_data.ts",
            "item_123_count.txt",
            "v1_api_routes.go",
            // "_main.js", // this defaults to kebab
            "_app_config.json",
            "_user_profile.png",
            "_get_sorted_data.ts",
            "_item_123_count.txt",
            // "_archive.tar.gz", // this defaults to kebab
            // "projects", // this defaults to kebab
            // ".projects", // this defaults to kebab
            "app_config",
            "user_profile",
            "get_sorted_data",
            "item_123_count",
            "v1_api_routes",
            // "_projects", // this defaults to kebab
            "_app_config",
            "_user_profile",
            "_get_sorted_data",
            "_item_123_count",
            "_archive_data",
        ];
        names
    }
    fn snake_names_as_kebab() -> Vec<&'static str> {
        let names = vec![
            // "main.js", // this defaults to kebab
            // ".main.js", // this defaults to kebab
            "app-config.json",
            "user-profile.png",
            "get-sorted-data.ts",
            "item-123-count.txt",
            "v1-api-routes.go",
            // "_main.js", // this defaults to kebab
            "_app-config.json",
            "_user-profile.png",
            "_get-sorted-data.ts",
            "_item-123-count.txt",
            // "_archive.tar.gz", // this defaults to kebab
            // "projects", // this defaults to kebab
            // ".projects", // this defaults to kebab
            "app-config",
            "user-profile",
            "get-sorted-data",
            "item-123-count",
            "v1-api-routes",
            // "_projects", // this defaults to kebab
            "_app-config",
            "_user-profile",
            "_get-sorted-data",
            "_item-123-count",
            "_archive-data",
        ];
        names
    }
    fn camel_names() -> Vec<&'static str> {
        let names = vec![
            // "main.js", // this defaults to kebab
            // ".main.js", // this defaults to kebab
            "appConfig.json",
            "userProfile.png",
            "getSortedData.ts",
            "item123Count.txt",
            "v1ApiRoutes.go",
            // "_main.js", // this defaults to kebab
            "_appConfig.json",
            "_userProfile.png",
            "_getSortedData.ts",
            "_item123Count.txt",
            // "_archive.tar.gz", // this defaults to kebab
            // "projects", // this defaults to kebab
            // ".projects", // this defaults to kebab
            "appConfig",
            "userProfile",
            "getSortedData",
            "item123Count",
            "v1ApiRoutes",
            // "_projects", // this defaults to kebab
            "_appConfig",
            "_userProfile",
            "_getSortedData",
            "_item123Count",
            "_archiveData",
        ];
        names
    }
    fn camel_names_as_kebab() -> Vec<&'static str> {
        let names = vec![
            // "main.js", // this defaults to kebab
            // ".main.js", // this defaults to kebab
            "app-config.json",
            "user-profile.png",
            "get-sorted-data.ts",
            "item123-count.txt",
            "v1-api-routes.go",
            // "_main.js", // this defaults to kebab
            "_app-config.json",
            "_user-profile.png",
            "_get-sorted-data.ts",
            "_item123-count.txt",
            // "_archive.tar.gz", // this defaults to kebab
            // "projects", // this defaults to kebab
            // ".projects", // this defaults to kebab
            "app-config",
            "user-profile",
            "get-sorted-data",
            "item123-count",
            "v1-api-routes",
            // "_projects", // this defaults to kebab
            "_app-config",
            "_user-profile",
            "_get-sorted-data",
            "_item123-count",
            "_archive-data",
        ];
        names
    }
    fn pascal_names() -> Vec<&'static str> {
        let names = vec![
            "Main.js",
            ".Main.js",
            "AppConfig.json",
            "UserProfile.png",
            "GetSortedData.ts",
            "Item123Count.txt",
            "V1ApiRoutes.go",
            "_Main.js",
            "_AppConfig.json",
            "_UserProfile.png",
            "_GetSortedData.ts",
            "_Item123Count.txt",
            "_Archive.tar.gz",
            "Projects",
            ".Projects",
            "AppConfig",
            "UserProfile",
            "GetSortedData",
            "Item123Count",
            "V1ApiRoutes",
            "_Projects",
            "_AppConfig",
            "_UserProfile",
            "_GetSortedData",
            "_Item123Count",
            "_ArchiveData",
        ];
        names
    }
    fn pascal_names_as_kebab() -> Vec<&'static str> {
        let names = vec![
            "main.js",
            ".main.js",
            "app-config.json",
            "user-profile.png",
            "get-sorted-data.ts",
            "item123-count.txt",
            "v1-api-routes.go",
            "_main.js",
            "_app-config.json",
            "_user-profile.png",
            "_get-sorted-data.ts",
            "_item123-count.txt",
            "_archive.tar.gz",
            "projects",
            ".projects",
            "app-config",
            "user-profile",
            "get-sorted-data",
            "item123-count",
            "v1-api-routes",
            "_projects",
            "_app-config",
            "_user-profile",
            "_get-sorted-data",
            "_item123-count",
            "_archive-data",
        ];
        names
    }
    fn no_convention_names() -> Vec<&'static str> {
        let names = vec![
            "..New Folder",
            "._New Folder",
            ".New Folder",
            "biology_notes_unit3_DO_NOT_DELETE.pdf",
            "Budget 2026 $$$ (FIXED).xlsx",
            "Class Notes Fall 2025",
            "cool music project [WIP]",
            "cool song edit final_v3_really_final.mp3",
            "Desktop Clean Up (Old)",
            "DO NOT DELETE",
            "Draft 1 final (1).docx",
            "essay_NEW_v2_FINAL.pdf",
            "family photo - summer vacation (1).jpeg",
            "IMG_4092.JPG",
            "IMPORTANT - READ THIS",
            "lab report - chemistry (backup).docx",
            "math homework ch1-4",
            "math homework chapter 4.pages",
            "misc stuff",
            "my resume 2026.pdf",
            "New Folder (2)",
            "New Folder - Copy",
            "New Folder",
            "Photos (1)",
            "Presentation_for_class_FINAL2.pptx",
            "Project Notes & Idea List.txt",
            "Project Stuff & Drafts",
            "receipts & invoices",
            "recipe - grandma's cookies.txt",
            // "screen shot 2026-03-12 at 4.15.22 PM.png",
            "stuff for website.zip",
            "Tax Documents 2025 $$$",
            "Taxes_2025_SIGNED(1).pdf",
            "Untitled document (2).docx",
            "Zoom Meeting Recording - July 4th.mp4",
            "zoom recordings - biology",
            "zoom recordings - biology.",
            "software ver-1.40.0-1.x86_64.rpm",
        ];
        names
    }
    fn convention_names() -> Vec<&'static str> {
        let names = vec![
            ".new-folder",
            ".new-folder",
            ".new-folder",
            "biology-notes-unit3-do-not-delete.pdf",
            "budget-2026-fixed.xlsx",
            "class-notes-fall-2025",
            "cool-music-project-wip",
            "cool-song-edit-final-v3-really-final.mp3",
            "desktop-clean-up-old",
            "do-not-delete",
            "draft-1-final-1.docx",
            "essay-new-v2-final.pdf",
            "family-photo-summer-vacation-1.jpeg",
            "img-4092.jpg",
            "important-read-this",
            "lab-report-chemistry-backup.docx",
            "math-homework-ch1-4",
            "math-homework-chapter-4.pages",
            "misc-stuff",
            "my-resume-2026.pdf",
            "new-folder-2",
            "new-folder-copy",
            "new-folder",
            "photos-1",
            "presentation-for-class-final2.pptx",
            "project-notes-idea-list.txt",
            "project-stuff-drafts",
            "receipts-invoices",
            "recipe-grandma-s-cookies.txt",
            // "screen-shot-2026-03-12-at-4-15-22-pm.png",
            "stuff-for-website.zip",
            "tax-documents-2025",
            "taxes-2025-signed-1.pdf",
            "untitled-document-2.docx",
            "zoom-meeting-recording-july-4th.mp4",
            "zoom-recordings-biology",
            "zoom-recordings-biology",
            "software-ver-1.40.0-1.x86-64.rpm",
        ];
        names
    }

    #[test]
    fn keb_to_snake() {
        let kebs = snake_names_as_kebab();
        let mut nest_of_kebs = vec![];
        for keb in kebs {
            let new_snake = kebab_to_others(keb, &Case::Snake).unwrap();
            nest_of_kebs.push(new_snake);
        }

        assert_eq!(nest_of_kebs, snake_names());
    }
    #[test]
    fn keb_to_camel() {
        let kebs = camel_names_as_kebab();
        let mut flock_of_kebab = vec![];
        for keb in kebs {
            let new_keb = kebab_to_others(keb, &Case::Camel).unwrap();
            flock_of_kebab.push(new_keb);
        }
        assert_eq!(flock_of_kebab, camel_names())
    }
    #[test]
    fn keb_to_pascals() {
        let kebs = pascal_names_as_kebab();
        let mut pascals = vec![];
        for keb in kebs {
            let new_pascal = kebab_to_others(keb, &Case::Pascal).expect(&format!("Error: {keb}"));
            pascals.push(new_pascal);
        }
        assert_eq!(pascals, pascal_names())
    }
    #[test]
    fn test_none_to_kebab() {
        let nones = no_convention_names();
        let mut kebabs_from_none = vec![];
        for none in &nones {
            let kebab =
                to_kebab(none, &Case::None).expect(&format!("This is not a kebab: {}", none));
            kebabs_from_none.push(kebab);
        }
        for kebab in &kebabs_from_none {
            assert!(check_for_kebab_case(kebab));
        }
        let target = convention_names();
        assert_eq!(kebabs_from_none, target);
    }

    #[test]
    fn test_snake_to_kebab() {
        let nest = snake_names();
        let mut kebab_nest = vec![];
        for snake in nest {
            let snake = to_kebab(snake, &Case::Snake).unwrap();
            kebab_nest.push(snake);
        }
        for new_snake in &kebab_nest {
            assert!(check_for_kebab_case(new_snake));
        }
        let target = snake_names_as_kebab();
        assert_eq!(kebab_nest, target);
    }
    #[test]
    fn test_camel_to_kebab() {
        let flock = camel_names();
        let mut kebab_flock = vec![];
        for camel in flock {
            let camel = to_kebab(camel, &Case::Camel).unwrap();
            kebab_flock.push(camel);
        }
        for new_snake in &kebab_flock {
            assert!(check_for_kebab_case(new_snake));
        }
        let target = camel_names_as_kebab();
        assert_eq!(kebab_flock, target);
    }
    #[test]
    fn test_pascal_to_kebab() {
        let pascal_group = pascal_names();
        let mut kebab_names = vec![];
        for pascal in pascal_group {
            let pascal = to_kebab(pascal, &Case::Pascal).unwrap();
            kebab_names.push(pascal);
        }
        for new_pascal in &kebab_names {
            assert!(check_for_kebab_case(new_pascal));
        }
        let target = pascal_names_as_kebab();
        assert_eq!(kebab_names, target);
    }
    #[test]
    fn all_kebab() {
        let examples = kebab_names();
        let kebab_tested: Vec<&str> = examples
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_kebab_case(&f))
            .collect();

        assert_eq!(kebab_tested, examples)
    }
    #[test]
    fn not_kebab() {
        let kebab_tested: Vec<&str> = no_convention_names()
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_kebab_case(&f))
            .collect();
        for i in &kebab_tested {
            println!("{:?}", i);
        }
        assert!(kebab_tested.is_empty())
    }
    #[test]
    fn all_snake() {
        let examples = snake_names();

        let snake_tested: Vec<&str> = examples
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_snake_case(&f))
            .collect();
        assert_eq!(snake_tested, examples)
    }
    #[test]
    fn not_snake() {
        let snakes: Vec<&str> = no_convention_names()
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_snake_case(&f))
            .collect();
        for i in &snakes {
            println!("{:?}", i);
        }
        assert!(snakes.is_empty())
    }
    #[test]
    fn all_camel() {
        let examples = camel_names();
        let camel_tested: Vec<&str> = examples
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_camel_case(&f))
            .collect();

        assert_eq!(camel_tested, examples)
    }
    #[test]
    fn not_camel() {
        let camels: Vec<&str> = no_convention_names()
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_camel_case(&f))
            .collect();
        for i in &camels {
            println!("{:?}", i);
        }
        assert!(camels.is_empty())
    }
    #[test]
    fn all_pascals() {
        let examples = pascal_names();

        let pascal_tested: Vec<&str> = examples
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_pascal_case(&f))
            .collect();
        assert_eq!(pascal_tested, examples)
    }
    #[test]
    fn not_pascals() {
        let pascals: Vec<&str> = no_convention_names()
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_pascal_case(&f))
            .collect();
        for i in &pascals {
            println!("{:?}", i);
        }
        assert!(pascals.is_empty())
    }
    #[test]
    fn check_casing() {
        let kebabs = kebab_names();
        for name in kebabs {
            assert_eq!(Case::Kebab, check_case(&name, Case::Kebab));
        }
        let snakes = snake_names();
        for snake in snakes {
            assert_eq!(Case::Snake, check_case(&snake, Case::Snake))
        }

        let camels = camel_names();
        for camel in camels {
            assert_eq!(Case::Camel, check_case(camel, Case::Camel))
        }

        let pascals = pascal_names();
        for pascal in pascals {
            assert_eq!(Case::Pascal, check_case(pascal, Case::Pascal))
        }
    }
}
