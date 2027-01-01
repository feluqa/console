//! Resolve external executables without invoking a
//! shell.

use crate::Error;
use ::std::env;
use ::std::format;
use ::std::fs;
use ::std::iter::Iterator;
use ::std::option::Option::{self, None, Some};
use ::std::path::{Path, PathBuf};
use ::std::result::Result::{self, Err, Ok};
use ::std::vec::Vec;

/// Find a binary without invoking it.
fn locate_binary(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let path = Path::new(name);
    if path.is_absolute()
        || path
            .components()
            .count()
            > 1
    {
        return candidate(path);
    }
    let paths = env::var_os("PATH")?;
    env::split_paths(&paths)
        .find_map(|dir| candidate(&dir.join(path)))
}

/// Check platform executable permissions.
fn executable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use ::std::os::unix::fs::PermissionsExt;
        metadata
            .permissions()
            .mode()
            & 0o111
            != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Resolve a native candidate without changing its
/// name.
fn candidate(path: &Path) -> Option<PathBuf> {
    #[cfg(windows)]
    if path
        .extension()
        .is_none()
    {
        use ::std::string::String;
        let extensions = env::var("PATHEXT")
            .unwrap_or_else(|_| {
                String::from(".EXE;.COM;.BAT;.CMD")
            });
        for extension in extensions.split(';') {
            let file = path.with_extension(
                extension.trim_start_matches('.'),
            );
            if executable(&file) {
                return ::std::path::absolute(file)
                    .ok();
            }
        }
        return None;
    }
    if executable(path) {
        ::std::path::absolute(path).ok()
    } else {
        None
    }
}

/// Validate only the tools declared by the selected
/// command.
pub(crate) fn check(
    command: &str,
    names: &'static [&'static str],
) -> Result<Vec<(&'static str, PathBuf)>, Error> {
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for &name in names {
        match locate_binary(name) {
            Some(path) => found.push((name, path)),
            None => missing.push(name),
        }
    }
    if missing.is_empty() {
        Ok(found)
    } else {
        Err(Error::failure(format!(
            "Command '{command}' requires: {}",
            missing.join(", "),
        )).hint("Install the required executables and add them to PATH."))
    }
}
