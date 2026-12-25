//! What a running timber names itself by: the version that timber's
//! installer wrote in `timber.version` beside the executable
//! (a-tool-reads-its-version-from-the-package-that-installed-it), then the
//! tree and the build that the program hands the library
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//! `timber --version` prints it, and the serving process tells it to each
//! asker.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use weir_resident::version::Version;

/// The file beside the executable in which an installer writes the version.
const FILE: &str = "timber.version";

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

/// This process's name, as its program gave it.
static OURS: OnceLock<Named> = OnceLock::new();

/// Names this process by `build` and by the version that stands beside its
/// executable now. A later install writes another version there, which is
/// not this process's, so it is read once, as the process starts.
pub(crate) fn name(build: Build) -> &'static Named {
    OURS.get_or_init(|| {
        let version = std::env::current_exe()
            .ok()
            .and_then(|executable| installed(&executable));
        Named::of(build, version)
    })
}

/// This process's name.
pub fn ours() -> Named {
    OURS.get()
        .cloned()
        .unwrap_or_else(|| Named::of(UNNAMED, None))
}

/// The version that the installer of `executable` wrote in the folder that
/// holds it, once every link to it is followed. A file that is missing, or
/// that holds anything but one line of a version, gives none.
fn installed(executable: &Path) -> Option<Version> {
    let executable = fs::canonicalize(executable).ok()?;
    let text = fs::read_to_string(executable.with_file_name(FILE)).ok()?;
    Version::parse(text.strip_suffix('\n').unwrap_or(&text))
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    const BUILD: Build = Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 1.99.1 for aarch64-apple-darwin",
    };

    #[test]
    fn the_line_names_the_version_the_tree_and_the_build() {
        assert_eq!(
            Named::of(BUILD, Version::parse("0.31.0")).line(),
            "0.31.0, tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, \
             built by rustc 1.99.1 for aarch64-apple-darwin"
        );
    }

    #[test]
    fn a_build_that_no_installer_placed_names_no_version() {
        let named = Named::of(BUILD, None);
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

    #[test]
    fn the_version_is_read_beside_the_file_that_a_link_ends_at() {
        let root = TempDir::new().unwrap();
        let installed_in = root.path().join("package");
        let linked_in = root.path().join("bin");
        fs::create_dir_all(&installed_in).unwrap();
        fs::create_dir_all(&linked_in).unwrap();
        let program = installed_in.join("timber");
        fs::write(&program, "").unwrap();
        fs::write(installed_in.join(FILE), "0.31.0-bolt.a-name.2\n").unwrap();
        fs::write(linked_in.join(FILE), "9.9.9\n").unwrap();
        let link = linked_in.join("timber");
        std::os::unix::fs::symlink(&program, &link).unwrap();
        for executable in [&program, &link] {
            assert_eq!(
                installed(executable),
                Version::parse("0.31.0-bolt.a-name.2"),
                "{}",
                executable.display()
            );
        }
    }

    #[test]
    fn a_file_that_gives_no_version_is_none() {
        let root = TempDir::new().unwrap();
        let program = root.path().join("timber");
        fs::write(&program, "").unwrap();
        assert_eq!(installed(&program), None, "with no file");
        for text in ["", "\n", "v0.31.0\n", "0.31\n", "0.31.0\n\n", "0.31.0+b1\n"] {
            fs::write(root.path().join(FILE), text).unwrap();
            assert_eq!(installed(&program), None, "{text:?}");
        }
    }
}
