pub use crate::grep_result::GrepResult;
use clap::Parser;
use rayon::prelude::*;
use regex::bytes::Regex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::{fs, io::Read, path::PathBuf};

mod grep_result;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// The regex pattern that the user provided
    regex: String,

    /// The paths in which mygrep should search, if empty, in the current directory
    paths: Vec<String>,
}

fn main() {
    // Parse arguments
    let args: Args = Args::parse();
    let regex = Regex::new(&args.regex).expect("Invalid regex pattern");

    // Collect all file paths
    let paths: Vec<PathBuf> = if args.paths.is_empty() {
        vec![std::env::current_dir().expect("Failed to get current directory")]
    } else {
        args.paths.iter().map(PathBuf::from).collect()
    };

    //collects file paths in parallel
    let file_paths = collect_file_paths(paths);

    let search_ctr = Arc::new(AtomicUsize::new(0));
    // Process files in parallel
    file_paths
        .par_iter()
        .for_each(|file_path| process_file(file_path, &regex, search_ctr.clone()));
}

/// Collects all file paths recursively in a directory
fn collect_file_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_par_iter()
        .flat_map_iter(|path| {
            if path.is_dir() {
                // Recursively collect paths in the directory
                let dir_paths = fs::read_dir(path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                    .collect();
                collect_file_paths(dir_paths)
            } else if path.is_file() {
                // Return the file path as a one-item Vec
                vec![path]
            } else {
                // Return an empty Vec for non-files and non-directories
                vec![]
            }
        })
        .collect()
}

/// Processes a single file: reads its content, searches for matches, and prints results
fn process_file(file_path: &PathBuf, regex: &Regex, ctr: Arc<AtomicUsize>) {
    if let Ok(mut file) = fs::File::open(file_path) {
        let mut content = Vec::new();
        if file.read_to_end(&mut content).is_ok() {
            let matches: Vec<_> = regex.find_iter(&content).collect();
            if !matches.is_empty() {
                let ctr = ctr.fetch_add(1, Ordering::SeqCst);
                let grep_result = GrepResult {
                    path: file_path.clone(),
                    content: content.clone(),
                    ranges: matches.iter().map(|m| m.start()..m.end()).collect(),
                    search_ctr: ctr,
                };

                // Print result
                println!("{}", grep_result);
            }
        }
    }
}
