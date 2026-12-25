//! What a running timber names itself by: its own version, which its
//! installer writes in the file `timber.version` beside its binary
//! (a-tool-reads-its-version-from-the-package-that-installed-it), then the
//! tree and the build that the program hands the library, which name no
//! commit and no version
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//! `timber --version` prints them, and the serving process tells them to
//! each asker.
//!
//! The version is weir-resident's: a SemVer version with no build
//! metadata, and no version is older than every version.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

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

/// What the program names its build by.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// The tree id of the files that the program was built from.
    pub tree: &'static str,
    /// `<compiler> for <target>`.
    pub built_by: &'static str,
}

/// The build of a process that no program named, which a unit test's is.
const UNNAMED: Build = Build {
    tree: "unknown",
    built_by: "unknown",
};

/// A running timber's name, as it tells another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    /// The version that its installer wrote, none where none did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The tree id of the files that it was built from.
    pub tree: String,
    /// `<compiler> for <target>`.
    pub built_by: String,
}

impl Named {
    /// The name of `build`, installed as `version` where that is known.
    fn of(build: Build, version: Option<Version>) -> Named {
        Named {
            version: version.map(|version| version.to_string()),
            tree: build.tree.to_string(),
            built_by: build.built_by.to_string(),
        }
    }

    /// The words of `timber --version` after the program's name.
    pub fn line(&self) -> String {
        let Named {
            version,
            tree,
            built_by,
        } = self;
        match version {
            Some(version) => format!("{version}, tree {tree}, built by {built_by}"),
            None => format!("tree {tree}, built by {built_by}"),
        }
    }
}

/// This process's build, as its program gave it.
static BUILD: OnceLock<Build> = OnceLock::new();

/// Names this process's build, and reads its version now: a later install
/// writes another version beside the executable, which is not this
/// process's.
pub(crate) fn name(build: Build) -> Named {
    Named::of(*BUILD.get_or_init(|| build), own())
}

/// This process's name.
pub fn ours() -> Named {
    Named::of(BUILD.get().copied().unwrap_or(UNNAMED), own())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;

    const BUILT: Build = Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 1.99.1 for aarch64-apple-darwin",
    };

    #[test]
    fn the_line_names_the_version_the_tree_and_the_build() {
        assert_eq!(
            Named::of(BUILT, Version::parse("0.31.0")).line(),
            "0.31.0, tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, \
             built by rustc 1.99.1 for aarch64-apple-darwin"
        );
    }

    #[test]
    fn a_build_that_no_installer_placed_names_no_version() {
        let named = Named::of(BUILT, None);
        assert_eq!(
            named.line(),
            "tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, \
             built by rustc 1.99.1 for aarch64-apple-darwin"
        );
        assert_eq!(
            serde_json::to_value(&named).unwrap(),
            serde_json::json!({
                "tree": "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
                "built_by": "rustc 1.99.1 for aarch64-apple-darwin",
            })
        );
    }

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
