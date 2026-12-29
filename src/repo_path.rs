//! Repository path identity.
//!
//! Windows' `std::fs::canonicalize` returns `\\?\`-prefixed verbatim paths,
//! while the git/gix calls that resolve a repository root return the normal
//! `C:\…` form. Two sides of the same path must compare equal anyway, or a
//! restored tab's load result gets discarded as stale and the app stays on
//! "Loading repository...". Everything that compares repository paths goes
//! through this module.

use std::path::{Path, PathBuf};

/// The normal (non-verbatim) form of `path`.
///
/// This does not touch the filesystem; it only strips the Windows extended
/// path prefix (`\\?\C:\…` and `\\?\UNC\server\share`). Use it before handing
/// a path to anything that displays or compares it. Canonicalisation on
/// Windows can produce this prefix even for paths that are already absolute;
/// git/gix never do.
pub fn simplified(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let backslashed = path.to_string_lossy().replace('/', "\\");
        if let Some(rest) = backslashed.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = backslashed.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
        PathBuf::from(backslashed)
    }
    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

/// The path in the form every comparison below uses.
///
/// Windows paths are case-insensitive and may arrive with either slash, while
/// Unix paths stay exact.
fn normalized(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from(simplified(path).to_string_lossy().to_lowercase())
    }
    #[cfg(not(windows))]
    {
        simplified(path)
    }
}

/// A key that compares equal for two spellings of the same repository path.
pub fn comparison_key(path: &Path) -> String {
    normalized(path).to_string_lossy().into_owned()
}

/// Whether two paths name the same repository root.
pub fn same_path(a: &Path, b: &Path) -> bool {
    normalized(a) == normalized(b)
}

/// Whether a load that returned `loaded_root` answers a request for `pending`.
///
/// `git` resolves any path inside a work tree to its root, so a request for a
/// subdirectory legitimately comes back as the parent. Comparing the
/// normalised paths keeps the Windows verbatim prefix and case differences from
/// turning that match into a dropped event, while `Path::starts_with` keeps a
/// sibling like `/work/api2` from matching `/work/api`.
pub fn matches(pending: &Path, loaded_root: &Path) -> bool {
    let pending = normalized(pending);
    let loaded_root = normalized(loaded_root);
    pending == loaded_root || pending.starts_with(&loaded_root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_load_for_the_requested_repository_is_accepted() {
        assert!(matches(Path::new("/work/api"), Path::new("/work/api")));
    }

    #[test]
    fn a_load_that_resolved_to_the_work_tree_root_is_accepted() {
        assert!(matches(
            Path::new("/work/api/src/deep"),
            Path::new("/work/api")
        ));
    }

    #[test]
    fn a_load_for_a_different_repository_is_rejected() {
        assert!(!matches(Path::new("/work/other"), Path::new("/work/api")));
    }

    #[test]
    fn a_sibling_with_a_shared_name_prefix_is_not_a_match() {
        assert!(!matches(Path::new("/work/api2"), Path::new("/work/api")));
    }

    #[cfg(windows)]
    mod windows {
        use super::*;

        #[test]
        fn verbatim_and_normal_spellings_match() {
            assert!(same_path(
                Path::new(r"\\?\C:\Users\me\GitSpark"),
                Path::new(r"C:\Users\me\GitSpark")
            ));
        }

        #[test]
        fn a_verbatim_request_matches_a_normal_root() {
            assert!(matches(
                Path::new(r"\\?\C:\Users\me\GitSpark\subdir"),
                Path::new(r"C:\Users\me\GitSpark")
            ));
        }

        #[test]
        fn case_and_slash_spelling_are_ignored() {
            assert!(same_path(
                Path::new(r"\\?\c:/users/ME/gitspark"),
                Path::new(r"C:\Users\me\GitSpark")
            ));
        }

        #[test]
        fn unc_verbatim_paths_still_match() {
            assert!(same_path(
                Path::new(r"\\?\UNC\server\share\repo"),
                Path::new(r"\\server\share\repo")
            ));
        }
    }
}
