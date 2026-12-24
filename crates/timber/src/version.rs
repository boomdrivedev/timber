//! timber's own version, which its installer writes in the file
//! `timber.version` beside its binary
//! (a-tool-reads-its-version-from-the-package-that-installed-it). The
//! binary itself names a revision and no version
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//!
//! The version is weir-resident's: a SemVer version with no build
//! metadata, and no version is older than every version.

use std::path::Path;
use std::sync::OnceLock;

pub use weir_resident::version::Version;

/// The file beside timber's executable that names the version of the
/// package that installed it.
pub const FILE: &str = "timber.version";

/// The version that [`FILE`] names in the folder of `executable`, found
/// through each link: one line, a newline after it allowed. None where the
/// file is absent or holds anything else.
pub fn beside(executable: &Path) -> Option<Version> {
    let real = std::fs::canonicalize(executable).ok()?;
    let text = std::fs::read_to_string(real.parent()?.join(FILE)).ok()?;
    Version::parse(text.strip_suffix('\n').unwrap_or(&text))
}

/// This process's own version, read one time, so a process that runs on
/// while an installer replaces the file keeps the version it started as.
pub fn own() -> Option<Version> {
    static OWN: OnceLock<Option<Version>> = OnceLock::new();
    OWN.get_or_init(read).clone()
}

#[cfg(not(test))]
fn read() -> Option<Version> {
    std::env::current_exe().ok().and_then(|own| beside(&own))
}

/// None in a unit test, which gives each version itself and reads no file
/// beside the test program.
#[cfg(test)]
fn read() -> Option<Version> {
    None
}

/// This process's own version as text, empty where it has none.
pub fn word() -> String {
    own().map(|version| version.to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;

    /// An executable in a folder of its own, with `text` in the file
    /// beside it where it is given.
    fn installed(text: Option<&str>) -> (TempDir, PathBuf) {
        let folder = TempDir::new().unwrap();
        let executable = folder.path().join("timber");
        std::fs::write(&executable, b"").unwrap();
        if let Some(text) = text {
            std::fs::write(folder.path().join(FILE), text).unwrap();
        }
        (folder, executable)
    }

    fn read_beside(text: &str) -> Option<String> {
        let (_folder, executable) = installed(Some(text));
        beside(&executable).map(|version| version.to_string())
    }

    #[test]
    fn a_linked_binary_has_the_version_beside_the_binary_it_links_to() {
        let (_folder, executable) = installed(Some("0.51.0\n"));
        let path = TempDir::new().unwrap();
        let (first, second) = (path.path().join("timber"), path.path().join("again"));
        std::os::unix::fs::symlink(&executable, &first).unwrap();
        std::os::unix::fs::symlink(&first, &second).unwrap();
        // A file beside the link is another package's.
        std::fs::write(path.path().join(FILE), "9.9.9\n").unwrap();
        assert_eq!(beside(&second), Some(Version::new(0, 51, 0)));
    }

    #[test]
    fn a_binary_with_no_file_beside_it_has_no_version() {
        let (_folder, executable) = installed(None);
        assert_eq!(beside(&executable), None);
        assert_eq!(beside(&executable.with_file_name("gone")), None);
    }

    #[test]
    fn a_file_that_holds_anything_but_one_version_is_no_version() {
        for text in [
            "",
            "\n",
            "v0.51.0",
            "0.51",
            "0.51.0\n0.52.0\n",
            "0.51.0\n\n",
            " 0.51.0",
            "0.51.0+build",
            "a build",
        ] {
            assert_eq!(read_beside(text), None, "{text:?}");
        }
        assert_eq!(read_beside("0.51.0").as_deref(), Some("0.51.0"));
    }

    #[test]
    fn a_prerelease_is_a_version_below_its_release() {
        let text = "0.51.0-bolt.stays-up.2";
        assert_eq!(read_beside(&format!("{text}\n")).as_deref(), Some(text));
        assert!(Version::parse(text) < Version::parse("0.51.0"));
        assert!(Version::parse(text) > Version::parse("0.50.9"));
    }
}
