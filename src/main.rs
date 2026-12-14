use crate::{config_builder::Configs, custom_dir_entry::CustomDirEntry};
use colored::Colorize;
use serde::Deserialize;
use std::{
    fs::{self, DirEntry},
    io::{self, Write},
    path::Path,
};
mod case;
mod config_builder;
mod custom_dir_entry;

fn main() {
    let target_dir = std::env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    let configs = Configs::search_configs(&target_dir).expect("Failed to parse configs");
    println!("{configs:?}");

    parse_dir(&target_dir, &configs);
}

fn parse_dir(target_dir: &Path, configs: &Configs) {
    let reads = read_directory(target_dir);
    let items_in_dir: Vec<CustomDirEntry> = reads
        .iter()
        .map(|entry| CustomDirEntry::new(entry, configs))
        .collect();

    let (directories, files): (Vec<_>, Vec<_>) = items_in_dir.iter().partition(|item| item.is_dir);

    let directories: Vec<_> = directories
        .into_iter()
        .filter(|dir| {
            if dir.name == ".git" {
                println!(
                    "{}",
                    format!("Skipping {} (git directory)", dir.name).green()
                );
                false
            } else {
                true
            }
        })
        .collect();

    if configs.recursive_mode {
        for dir in &directories {
            if configs.ignore_dotfiles && dir.is_dotfile {
                println!("{}", format!("Skipping {} (dotfile)", dir.name).green());
            } else {
                parse_dir(&dir.item_data.path(), configs);
            }
        }
    }

    println!("\nWorking on the following dir: {}", target_dir.display());

    if !reads.is_empty() {
        for dir in &directories {
            dir.pretty_print();
        }
        for file in &files {
            file.pretty_print();
        }
    }

    let marked_count = items_in_dir
        .iter()
        .filter(|item| item.marked_to_rename)
        .count();
    let renameable_count = items_in_dir
        .iter()
        .filter(|item| item.marked_to_rename && item.new_name.is_some())
        .count();

    if renameable_count > 0 {
        println!("\n{} items on: {:?}", items_in_dir.len(), target_dir);
        if marked_count != renameable_count {
            println!(
                "{marked_count} items were marked to rename, but we can only provide names for {renameable_count}"
            );
        }

        if ask_confirmation(renameable_count) {
            for dir in &directories {
                dir.rename();
            }
            for file in &files {
                file.rename();
            }
        } else {
            println!("No changes were made!");
        }
    } else if marked_count > 0 {
        println!(
            "We're sorry, {marked_count} items were marked to rename, but we couldn't get you names for them"
        );
    } else {
        println!("Nothing to do here");
    }
}

fn read_directory(path: &Path) -> Vec<DirEntry> {
    if path.parent().is_none() {
        panic!("Working on the root dir is not allowed!");
    }

    let read = fs::read_dir(path)
        .unwrap_or_else(|_| panic!("Failed to read the directory: {}", path.display()));

    read.map(|entry| entry.expect("Failed to read directory entry"))
        .collect()
}

fn ask_confirmation(count: usize) -> bool {
    const MAX_ATTEMPTS: usize = 3;

    for attempt in 1..=MAX_ATTEMPTS {
        print!("Rename {count} items? y/[n]: ");
        let _ = io::stdout().flush();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read confirmation input!");

        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "" | "n" | "no" => return false,
            _ => {
                if attempt < MAX_ATTEMPTS {
                    println!("Please enter 'y' or 'n' (attempt {attempt} of {MAX_ATTEMPTS}).");
                }
            }
        }
    }

    false
}

#[derive(Debug, PartialEq, Clone, Deserialize)]
pub enum Case {
    Kebab,
    Snake,
    Camel,
    Pascal,
    None,
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs::File, path::PathBuf};

    fn getter_dirnames() -> Vec<&'static str> {
        let dummy_dirs = vec![
            "kebab-dir",
            "snaky_dir",
            "PascalDir",
            "camelDir",
            "dummYd🥶ir",
        ];
        dummy_dirs
    }
    fn getter_filenames() -> Vec<&'static str> {
        let dummy_files = vec![
            "kebab-file.rs",
            "double-kebab-file.rs",
            "snaky_dir.rs",
            "double_snaky_dir.rs",
            "PascalDir.rs",
            "DoublePascalDir.rs",
            "camelDir.rs",
            "doubleCamelDir.rs",
            "dummYd🥶ir.rs",
        ];
        dummy_files
    }
    // This function is marked as a test but it's actual purpose is to create dummy files/dirs to work with
    #[test]
    #[ignore = "not an actual test"]
    fn create_temporal_files_and_dirs() {
        let path = PathBuf::from("dummy");
        let dummy_dirs = getter_dirnames();
        let dummy_files = getter_filenames();

        for dir_name in dummy_dirs {
            let dir_path = &path.join(dir_name);
            let _ = fs::create_dir_all(dir_path).expect("Failed to create directory");
        }
        for dummy in &dummy_files {
            let file_path = &path.join(dummy);
            let _ = File::create(file_path);
        }
    }
}
