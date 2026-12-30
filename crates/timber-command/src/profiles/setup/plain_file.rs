//! The file that an address of SecretSpec's keeps a key in as plain text, and
//! whether git could take it into a commit. SecretSpec has two such providers:
//! `dotenv`, whose address is a file, and `file`, whose address is a folder
//! with a file for each key.

use std::path::{Path, PathBuf};

use timber_seams::{Seam, Source};
use url::Url;

use super::{as_shown, PROFILE, PROJECT};
use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};
use crate::profiles::sent::one_line;
use crate::profiles::target::adapter::making::decoded;

/// A file that holds keys in plain text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlainFile {
    /// Its path, as the address gives it.
    pub path: String,
    /// Why no key is written there: git tracks it, does not ignore it, or could
    /// not be asked.
    pub refused: Option<String>,
}

impl PlainFile {
    /// The file that the place at `address` keeps `key` in; none where no file
    /// holds it in plain text.
    pub fn of(address: &str, key: &str) -> Option<PlainFile> {
        let (scheme, rest) = address.split_once("://")?;
        if !["dotenv", "file"].contains(&scheme) {
            return None;
        }
        let Some(path) = named(scheme, rest, key) else {
            return Some(PlainFile {
                path: as_shown(rest),
                refused: Some("timber cannot read which file its address names".into()),
            });
        };
        Some(PlainFile {
            path: as_shown(&path.to_string_lossy()),
            refused: refused(&from_home(&path)),
        })
    }
}

/// The path that SecretSpec reads in `rest`, what follows the scheme: it
/// encodes what an address cannot hold, and reads the address's host as the
/// path's first part.
fn named(scheme: &str, rest: &str, key: &str) -> Option<PathBuf> {
    let encoded: String = rest
        .chars()
        .map(|c| match c {
            ' ' | '<' | '>' | '[' | ']' | '|' | '^' | '\\' => format!("%{:02X}", u32::from(c)),
            c => c.to_string(),
        })
        .collect();
    let address = Url::parse(&format!("{scheme}://{encoded}")).ok()?;
    let host = decoded(address.host_str().unwrap_or_default())?;
    let path = decoded(address.path())?;
    let path = if path == "/" { String::new() } else { path };
    if scheme == "dotenv" {
        let whole = format!("{host}{path}");
        return Some(if whole.is_empty() { ".env" } else { &whole }.into());
    }
    let folder = match host.as_str() {
        "." => path.trim_start_matches('/').to_string(),
        host => format!("{host}{path}"),
    };
    Some(Path::new(&folder).join(PROJECT).join(PROFILE).join(key))
}

/// `path` with a first `~` read as the person's home.
fn from_home(path: &Path) -> PathBuf {
    match (path.strip_prefix("~"), std::env::var_os("HOME")) {
        (Ok(rest), Some(home)) => Path::new(&home).join(rest),
        _ => path.to_path_buf(),
    }
}

/// Why no key is written to `path`; none where no repository of git's holds
/// it, or one that ignores it.
fn refused(path: &Path) -> Option<String> {
    let Some(real) = real(path) else {
        return Some("where its path leads cannot be read".into());
    };
    let is_held = |folder: &&Path| folder.join(".git").exists();
    let checkout = real.ancestors().skip(1).find(is_held)?;
    let git = Tool::new("git", Source::new(Seam::Host, "git"));
    let asked = |args: &[&str]| {
        let path = real.to_string_lossy();
        let args = [args, &["--", &path]].concat();
        git.ran(Some(checkout), &args, GIT_REPOSITORY_ENV, &[])
    };
    // git says that it ignores no file that it tracks.
    let ran = match asked(&["check-ignore", "-q"]) {
        Ok(ran) => ran,
        Err(not) => {
            return Some(format!(
                "git could not be asked whether it ignores it: {not}"
            ))
        }
    };
    match ran.code {
        Some(0) => None,
        Some(1) => {
            let tracked = asked(&["ls-files", "--error-unmatch"]);
            Some(match tracked {
                Ok(ran) if ran.code == Some(0) => "git tracks it".into(),
                _ => "git does not ignore it".into(),
            })
        }
        _ => Some(format!(
            "git did not say whether it ignores it, {}: {}",
            ran.status,
            one_line(&String::from_utf8_lossy(&ran.stderr))
        )),
    }
}

/// Where a write to `path` lands, each link on the way followed; none where
/// one leads nowhere.
fn real(path: &Path) -> Option<PathBuf> {
    let path = std::path::absolute(path).ok()?;
    let there = path.ancestors().find(|at| at.symlink_metadata().is_ok())?;
    let found = there.canonicalize().ok()?;
    let rest = path.strip_prefix(there).ok()?;
    Some(match rest.as_os_str().is_empty() {
        true => found,
        false => found.join(rest),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use tempfile::TempDir;

    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Ran};

    // Requirement: A key goes to no file that git could commit

    #[test]
    fn the_file_is_the_one_that_secretspec_writes() {
        for (address, path) in [
            ("dotenv://site/keys.env", "site/keys.env"),
            ("dotenv://.env", ".env"),
            ("dotenv://", ".env"),
            ("dotenv:///srv/my keys", "/srv/my keys"),
            ("dotenv://site/a/../keys.env", "site/keys.env"),
            ("dotenv://site%2Fkeys.env", "site/keys.env"),
            ("file:///srv/keys", "/srv/keys/timber/default/KEY"),
            ("file://./keys", "keys/timber/default/KEY"),
        ] {
            let (scheme, rest) = address.split_once("://").unwrap();
            let read = named(scheme, rest, "KEY").unwrap();
            assert_eq!(read, Path::new(path), "{address}");
        }
        for address in ["vault://kv/site", "sops://keys.yaml", "onepassword://acme"] {
            assert_eq!(PlainFile::of(address, "KEY"), None);
        }
    }

    #[test]
    fn a_home_is_the_persons() {
        under_env(&[("HOME", "/home/ada")], || {
            assert_eq!(from_home(Path::new("~/keys")), Path::new("/home/ada/keys"));
            assert_eq!(from_home(Path::new("a/~/keys")), Path::new("a/~/keys"));
        });
    }

    /// What is said of `file` in a checkout whose git exits `ignores` where it
    /// is asked whether it ignores a file, and `tracks` whether it tracks one.
    fn said(checkout: &Path, file: &str, ignores: i32, tracks: i32) -> Option<String> {
        let _git = StandIn::new("git", move |call| {
            let code = match call.args_text()[0].as_str() {
                "check-ignore" => ignores,
                "ls-files" => tracks,
                other => panic!("git was asked {other}"),
            };
            Ok(Ran::exited(code, "", "fatal: no"))
        });
        let address = format!("dotenv://{}", checkout.join(file).display());
        PlainFile::of(&address, "KEY").unwrap().refused
    }

    #[test]
    fn a_file_that_git_tracks_or_does_not_ignore_is_refused_with_the_reason() {
        let checkout = TempDir::new().unwrap();
        fs::create_dir(checkout.path().join(".git")).unwrap();
        let said = |ignores, tracks| said(checkout.path(), "site/keys.env", ignores, tracks);
        assert_eq!(said(0, 1), None);
        assert_eq!(said(1, 0).unwrap(), "git tracks it");
        assert_eq!(said(1, 1).unwrap(), "git does not ignore it");
        assert!(said(128, 128).unwrap().contains("fatal: no"));
    }

    #[test]
    fn a_link_is_followed_to_the_file_that_is_written() {
        let home = TempDir::new().unwrap();
        let checkout = home.path().join("checkout");
        fs::create_dir_all(checkout.join(".git")).unwrap();
        // Outside a checkout git is not asked, and a unit test that starts it
        // panics.
        let outside = format!("dotenv://{}/keys.env", home.path().display());
        assert_eq!(PlainFile::of(&outside, "KEY").unwrap().refused, None);
        symlink(&checkout, home.path().join("link")).unwrap();
        assert!(said(home.path(), "link/keys.env", 1, 1).is_some());
        symlink(home.path().join("gone"), home.path().join("dangling")).unwrap();
        let dangling = said(home.path(), "dangling", 0, 1).unwrap();
        assert!(dangling.contains("cannot be read"), "{dangling}");
    }
}
