//! npm's pack: the package whose `package.json` is the shallowest an
//! output holds, copied with the files the build left under it into a
//! scratch directory, its version set there with `npm pkg set` and packed
//! with `npm pack --ignore-scripts`, so the build's own files are never
//! edited and no script of the package runs
//! (publish-offers-only-what-the-verdicts-name-and-moves-nothing). The
//! tarball is the artifact's bytes as npm wrote them
//! (bytes-are-written-only-under-their-own-digest), named in npm by the
//! package's own name.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use timber_seams::{
    ArtifactMeta, Ecosystem, EcosystemName, Output, Packed, SeamError, SeamResult, Version, Why,
};

use super::{NpmProjection, ECOSYSTEM};
use crate::profiles::run::{Ran, Tool};

/// What `npm pack --json` says of the one tarball it made.
#[derive(Deserialize)]
struct PackedJson {
    name: String,
    version: String,
    filename: String,
}

/// `npm` run in `at` with `args`, under `path` where given, its notices
/// of updates and funding off: its standard output, refused with its own
/// words where it exits other than 0 ([`words`]), unreadable naming the
/// command and the signal where one ended it, since npm then refused
/// nothing, and unreadable naming `npm` with the system's words where it
/// cannot be run (absent-refused-and-unreadable-are-three-answers).
fn npm(path: Option<&OsStr>, at: &Path, args: &[&OsStr]) -> SeamResult<Vec<u8>> {
    let source = NpmProjection::source();
    let off = OsStr::new("false");
    let mut set = vec![
        ("npm_config_update_notifier", off),
        ("npm_config_fund", off),
        ("npm_config_audit", off),
    ];
    if let Some(path) = path {
        set.push(("PATH", path));
    }
    let tool = Tool::new("npm", source.clone());
    let ran = tool
        .ran(Some(at), args, &[], &set)
        .map_err(|not| match not {
            SeamError::Unreadable(u) => SeamError::unreadable(&source, "npm", u.said),
            not => not,
        })?;
    match ran.code {
        Some(0) => Ok(ran.stdout),
        Some(_) => Err(SeamError::refused(
            &source,
            Why::Said,
            Some(words(args, &ran)),
        )),
        None => Err(tool.failed(args, &ran)),
    }
}

/// Why npm refused the run `ran` of `args`: its standard error verbatim;
/// where that is blank, as under a log level of `silent`, its standard
/// output, where `--json` writes the error; and where both are, the command
/// and its exit, saying that npm gave no reason.
fn words(args: &[&OsStr], ran: &Ran) -> String {
    [&ran.stderr, &ran.stdout]
        .into_iter()
        .map(|said| String::from_utf8_lossy(said))
        .find(|said| !said.trim().is_empty())
        .map_or_else(
            || {
                let args: Vec<_> = args.iter().map(|arg| arg.to_string_lossy()).collect();
                format!(
                    "npm {} ended with {} and gave no reason",
                    args.join(" "),
                    ran.status
                )
            },
            |said| said.into_owned(),
        )
}

/// The shallowest `package.json` among `output`'s files; refused naming
/// the output where it holds none.
fn manifest(output: &Output) -> SeamResult<&Path> {
    output
        .files
        .iter()
        .map(Path::new)
        .filter(|file| file.file_name() == Some(OsStr::new("package.json")))
        .min_by_key(|file| file.components().count())
        .ok_or_else(|| {
            SeamError::refused(
                &NpmProjection::source(),
                Why::Said,
                Some(format!(
                    "the output {} holds no package.json, and the npm projection packs the \
                     package one names",
                    output.name
                )),
            )
        })
}

/// `output` packed at `version` by the npm `path` finds, or the
/// process's own where it names none.
pub(super) fn pack(path: Option<&OsStr>, output: &Output, version: &Version) -> SeamResult<Packed> {
    let source = NpmProjection::source();
    let package_json = manifest(output)?;
    let dir = package_json.parent().unwrap_or(Path::new(""));
    let scratch = tempfile::tempdir().map_err(|e| {
        SeamError::unreadable(
            &source,
            "a scratch directory to pack in",
            Some(e.to_string()),
        )
    })?;
    let package = scratch.path().join("package");
    let packed = scratch.path().join("packed");
    let unwritten = |at: &Path, e: std::io::Error| {
        SeamError::unreadable(&source, at.display().to_string(), Some(e.to_string()))
    };
    fs::create_dir_all(&packed).map_err(|e| unwritten(&packed, e))?;
    for file in output.files.iter().map(Path::new) {
        let Ok(relative) = file.strip_prefix(dir) else {
            continue;
        };
        let to = package.join(relative);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| unwritten(parent, e))?;
        }
        fs::copy(file, &to).map_err(|e| unwritten(file, e))?;
    }

    let set = format!("version={version}");
    npm(
        path,
        &package,
        &["pkg".as_ref(), "set".as_ref(), set.as_ref()],
    )?;
    let listed = npm(
        path,
        &package,
        &[
            "pack".as_ref(),
            "--json".as_ref(),
            "--ignore-scripts".as_ref(),
            "--pack-destination".as_ref(),
            packed.as_os_str(),
        ],
    )?;
    let unread =
        |said: String| SeamError::unreadable(&source, "what npm pack --json printed", Some(said));
    let listed: Vec<PackedJson> =
        serde_json::from_slice(&listed).map_err(|e| unread(e.to_string()))?;
    let [made] = <[PackedJson; 1]>::try_from(listed)
        .map_err(|listed| unread(format!("{} tarballs, and a pack makes one", listed.len())))?;
    if made.version != version.as_str() {
        return Err(SeamError::refused(
            &source,
            Why::Said,
            Some(format!(
                "npm packed {} at {}, and the version given is {version}",
                made.name, made.version
            )),
        ));
    }
    let tarball = packed.join(&made.filename);
    let bytes = fs::read(&tarball).map_err(|e| unwritten(&tarball, e))?;
    let meta = ArtifactMeta::new(
        Ecosystem::new(ECOSYSTEM),
        EcosystemName::new(made.name),
        version.clone(),
    )
    .map_err(|bad| SeamError::refused(&source, Why::Said, Some(bad.to_string())))?;
    Ok(Packed {
        bytes,
        meta: Some(meta),
        same_again: false,
    })
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;
    use timber_fakes::Alone;
    use timber_seams::{BuildId, OutputName, Projection, Seam};

    use super::*;
    use crate::profiles::projection::npm::NpmProjection;
    use crate::profiles::run::stand_in::StandIn;

    /// A projection that hands npm a `PATH` of an empty directory of its
    /// own.
    fn projection(dir: &TempDir) -> NpmProjection {
        let store = timber_fakes::FakeStore::new();
        let empty = dir.path().join("bin");
        fs::create_dir_all(&empty).unwrap();
        NpmProjection::new(dir.path(), Box::new(store), "http://127.0.0.1:7420/").with_path(empty)
    }

    #[test]
    fn an_output_with_no_package_json_is_refused_naming_it_and_runs_nothing() {
        let npm = StandIn::quiet("npm");
        let dir = TempDir::new().unwrap();
        let readme = dir.path().join("dist/README.md");
        fs::create_dir_all(readme.parent().unwrap()).unwrap();
        fs::write(&readme, "# widget\n").unwrap();
        let output = Output {
            name: OutputName::new("widget"),
            files: vec![readme.display().to_string()],
        };
        let packed = projection(&dir).pack(
            &output,
            &BuildId::new("b7e1"),
            Some(&Alone::new(&output, "1.4.0").at()),
        );
        match packed {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.source.seam, Seam::Projection);
                let said = r.said.unwrap();
                assert!(said.contains("widget"), "{said}");
                assert!(said.contains("no package.json"), "{said}");
            }
            other => panic!("an output with no package.json answered {other:?}"),
        }
        assert_eq!(npm.calls(), [], "npm ran");
    }

    /// What a pack answers where npm's first run answers `ran`.
    fn refused_by(ran: Ran) -> SeamError {
        let _npm = StandIn::new("npm", move |_| Ok(ran.clone()));
        let dir = TempDir::new().unwrap();
        let manifest = dir.path().join("package.json");
        fs::write(&manifest, r#"{"name":"@family/widget","version":"0.0.0"}"#).unwrap();
        let output = Output {
            name: OutputName::new("widget"),
            files: vec![manifest.display().to_string()],
        };
        let alone = Alone::new(&output, "1.4.0");
        projection(&dir)
            .pack(&output, &BuildId::new("b7e1"), Some(&alone.at()))
            .expect_err("a run of npm that failed packed")
    }

    #[test]
    fn a_refusal_of_npms_says_why_whichever_stream_it_wrote_or_none() {
        let json = r#"{"error":{"code":"ENOENT","summary":"no such file"}}"#;
        for (stdout, stderr, says) in [
            (json, "npm error code ENOENT\n", "npm error code ENOENT\n"),
            (json, "\n", json),
            (
                "",
                "",
                "npm pkg set version=1.4.0 ended with exit status: 1 and gave no reason",
            ),
        ] {
            match refused_by(Ran::exited(1, stdout, stderr)) {
                SeamError::Refused(r) => assert_eq!(r.said.as_deref(), Some(says)),
                other => panic!("npm's refusal answered {other:?}"),
            }
        }
    }

    #[test]
    fn an_npm_that_a_signal_ended_is_unreadable_naming_the_command_and_the_signal() {
        let killed = Ran {
            code: None,
            status: "signal: 9 (SIGKILL)".into(),
            stdout: Vec::new(),
            stderr: Vec::new(),
            facts: Default::default(),
        };
        match refused_by(killed) {
            SeamError::Unreadable(u) => {
                assert_eq!(u.what, "npm pkg set version=1.4.0");
                assert_eq!(u.said.as_deref(), Some("signal: 9 (SIGKILL)"));
            }
            other => panic!("an npm that a signal ended answered {other:?}"),
        }
    }

    #[test]
    fn an_npm_that_cannot_be_run_is_unreadable_naming_npm() {
        let npm = StandIn::missing("npm");
        let dir = TempDir::new().unwrap();
        let manifest = dir.path().join("dist/package.json");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, r#"{"name":"@family/widget","version":"0.0.0"}"#).unwrap();
        let output = Output {
            name: OutputName::new("widget"),
            files: vec![manifest.display().to_string()],
        };
        let packed = projection(&dir).pack(
            &output,
            &BuildId::new("b7e1"),
            Some(&Alone::new(&output, "1.4.0").at()),
        );
        match packed {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.what, "npm");
                assert_eq!(
                    u.said.as_deref(),
                    Some("No such file or directory (os error 2)")
                );
            }
            other => panic!("an npm that cannot be run answered {other:?}"),
        }
        assert_eq!(
            fs::read_to_string(&manifest).unwrap(),
            r#"{"name":"@family/widget","version":"0.0.0"}"#,
            "the build's own package.json was edited"
        );
        let call = npm.calls().remove(0);
        assert_eq!(call.args_text(), ["pkg", "set", "version=1.4.0"]);
        assert_eq!(call.var("PATH"), Some(dir.path().join("bin").as_os_str()));
        for off in [
            "npm_config_update_notifier",
            "npm_config_fund",
            "npm_config_audit",
        ] {
            assert_eq!(call.var(off), Some(OsStr::new("false")), "{off}");
        }
    }
}
