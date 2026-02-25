use std::{
    fs, io,
    path::{Path, PathBuf},
    process,
};

use clap::Parser;
use walkdir::{DirEntry, WalkDir};

mod printer;
use printer::Printer;

/// Simple and cross platform cli file/directory deletion tool.
#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = None,
    after_help = "License: GNU GPL v3 (or later). See LICENSE for details.\nThis program comes with ABSOLUTELY NO WARRANTY."
)]
struct Args {
    /// Verbose
    #[arg(short, long, conflicts_with = "quiet")]
    verbose: bool,

    /// Quiet
    #[arg(short, long)]
    quiet: bool,

    /// Path
    #[arg(required = true, num_args = 1..)]
    paths: Vec<PathBuf>,
}

fn remove_non_directory_path(path: &Path, file_type: fs::FileType) -> io::Result<()> {
    if !file_type.is_symlink() {
        return fs::remove_file(path);
    }

    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(file_err) => {
            #[cfg(windows)]
            {
                // Windows directory symlinks/junction-like links may require RemoveDirectory.
                match fs::remove_dir(path) {
                    Ok(()) => Ok(()),
                    Err(_) => Err(file_err),
                }
            }
            #[cfg(not(windows))]
            {
                Err(file_err)
            }
        }
    }
}

fn main() {
    let args: Args = Args::parse();
    let mut deleted_files: u64 = 0;
    let mut deleted_directories: u64 = 0;
    let mut errors: u64 = 0;

    let printer: Printer = Printer::new(&args);

    for cur_path in args.paths.iter() {
        let metadata = match fs::symlink_metadata(cur_path) {
            Ok(metadata) => metadata,
            Err(err) => {
                printer.stderr(format_args![
                    "Failed to get metadata for {}: {}",
                    cur_path.display(),
                    err
                ]);
                errors += 1;
                continue;
            }
        };
        let file_type = metadata.file_type();

        if !file_type.is_dir() {
            printer.verbose(format_args!["Deleting: {}", cur_path.display()]);

            if let Err(err) = remove_non_directory_path(cur_path, file_type) {
                printer.stderr(format_args![
                    "Failed to delete file {}: {}",
                    cur_path.display(),
                    err
                ]);
                errors += 1;
            } else {
                deleted_files += 1;
            }
        } else if file_type.is_dir() {
            let walk_dir: WalkDir = WalkDir::new(cur_path)
                .contents_first(true)
                .follow_links(false)
                .follow_root_links(false);

            for entry_res in walk_dir.into_iter() {
                let unwrapped_entry: DirEntry = match entry_res {
                    Ok(entry) => entry,
                    Err(err) => {
                        printer.stderr(format_args!["Failed to get entry: {}", err]);
                        errors += 1;
                        continue;
                    }
                };

                printer.verbose(format_args![
                    "Deleting: {}",
                    unwrapped_entry.path().display()
                ]);
                let entry_metadata = match fs::symlink_metadata(unwrapped_entry.path()) {
                    Ok(metadata) => metadata,
                    Err(err) => {
                        printer.stderr(format_args![
                            "Failed to get metadata for {}: {}",
                            unwrapped_entry.path().display(),
                            err
                        ]);
                        errors += 1;
                        continue;
                    }
                };
                let entry_file_type = entry_metadata.file_type();
                if entry_file_type.is_dir() {
                    if let Err(err) = fs::remove_dir(unwrapped_entry.path()) {
                        printer.stderr(format_args![
                            "Failed to delete dir {}: {}",
                            unwrapped_entry.path().display(),
                            err
                        ]);
                        errors += 1;
                    } else {
                        deleted_directories += 1;
                    }
                } else {
                    if let Err(err) =
                        remove_non_directory_path(unwrapped_entry.path(), entry_file_type)
                    {
                        printer.stderr(format_args![
                            "Failed to delete file {}: {}",
                            unwrapped_entry.path().display(),
                            err
                        ]);
                        errors += 1;
                    } else {
                        deleted_files += 1;
                    }
                }
            }
        }
    }

    if args.verbose {
        printer.stdout("==========");
    }

    if deleted_files != 0 {
        printer.stdout(format_args!["Deleted files: {}", deleted_files]);
    }

    if deleted_directories != 0 {
        printer.stdout(format_args!["Deleted directories: {}", deleted_directories]);
    }

    if errors != 0 {
        printer.stdout(format_args!["Errors: {}", errors]);
        process::exit(1);
    }
}
