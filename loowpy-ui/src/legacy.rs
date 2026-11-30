use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Locate the existing Loowpy bootstrapper during the incremental Rust migration.
pub fn find_legacy_launcher() -> Option<PathBuf> {
    if let Some(path) = env::var_os("LOOWPY_LEGACY_LAUNCHER").map(PathBuf::from) {
        if path.is_file() && !is_current_executable(&path) {
            return Some(path);
        }
    }

    let current = env::current_exe().ok()?;
    let mut directory = current.parent();

    for _ in 0..6 {
        let Some(base) = directory else {
            break;
        };

        for name in ["Loowpy.exe", "Loowpy-QA.exe", "Loowpy.Legacy.exe"] {
            let candidate = base.join(name);
            if candidate.is_file() && !same_file(&candidate, &current) {
                return Some(candidate);
            }
        }

        directory = base.parent();
    }

    None
}

pub fn launch(args: &[&str]) -> Result<(), String> {
    let executable = find_legacy_launcher().ok_or_else(|| {
        "The Loowpy launch engine could not be found. Install Loowpy alongside Loowpy.UI.exe, or set LOOWPY_LEGACY_LAUNCHER to its full path.".to_owned()
    })?;

    Command::new(&executable)
        .args(args)
        .current_dir(executable.parent().unwrap_or_else(|| Path::new(".")))
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not start the Loowpy launch engine: {error}"))
}

fn is_current_executable(candidate: &Path) -> bool {
    env::current_exe()
        .ok()
        .is_some_and(|current| same_file(candidate, &current))
}

fn same_file(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}
