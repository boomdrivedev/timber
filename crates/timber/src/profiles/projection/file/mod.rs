//! The projection for a file: an output the build left as one file,
//! packed as that file's own bytes, so the bytes the checks passed are
//! the bytes offered. It runs no packager and opens no archive; the
//! version is in the metadata and never in the bytes, so one output
//! packs to the same bytes under every version
//! (the-version-is-derived-from-history-after-the-landing). A directory
//! is published by a task that leaves an archive of it, since timber
//! builds nothing
//! (publish-offers-only-what-the-verdicts-name-and-moves-nothing).
//!
//! It packs no cache entries: a pack with no version and a render of
//! cache entries answer absent naming them, and read and write nothing.
//! Its render of artifacts is not built and answers absent. Its clients
//! read files, so serve answers absent naming serving for every request
//! and asks the core nothing
//! (sync-renders-each-ecosystems-own-layout-under-the-policy). A file
//! has no lockfile, so pinned answers absent naming the lockfile for
//! every checkout, and reads nothing
//! (the-core-closes-a-layout-through-the-projection-and-the-store). A
//! file has no manifest either, so requires and satisfying answer none,
//! an empty list, and read nothing.

use timber_seams::{
    no_cache_entries, no_lockfile, no_serving, Artifact, BuildId, Contents, Layout, Miss, Output,
    PackAt, Packed, Pin, Projection, Range, Rendered, Request, Requirement, Response, Seam,
    SeamResult, Source, Version,
};

use super::{meta, not_built, one_file, read};

/// The ecosystem this projection packs in, as the policy file's
/// `[projections]` names it.
pub const ECOSYSTEM: &str = "file";

/// The file projection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileProjection;

impl FileProjection {
    pub fn new() -> FileProjection {
        FileProjection
    }

    /// The projection seam and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Projection, ECOSYSTEM)
    }
}

impl Projection for FileProjection {
    /// The output's one file's bytes unchanged, named by the output and
    /// the version, packing the same again at every build identity;
    /// absent for a cache entry, which it packs none of.
    fn pack(
        &self,
        output: &Output,
        _: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        let source = FileProjection::source();
        let Some(&PackAt { version, .. }) = version else {
            return Err(no_cache_entries(&source));
        };
        let file = one_file(output, &source, ECOSYSTEM)?;
        let bytes = read(file, &source)?;
        Ok(Packed {
            bytes,
            meta: Some(meta(ECOSYSTEM, output, version, &source)?),
            same_again: true,
        })
    }

    fn render(&self, contents: Contents<'_>, _: &str) -> SeamResult<Rendered> {
        let source = FileProjection::source();
        match contents {
            Contents::Artifacts(_) => Err(not_built("render", ECOSYSTEM, &source)),
            Contents::CacheEntries(_) => Err(no_cache_entries(&source)),
        }
    }

    /// Absent naming serving for every request, since the ecosystem's
    /// clients read files; the core is asked nothing
    /// (sync-renders-each-ecosystems-own-layout-under-the-policy).
    fn serve(&self, _: &Layout, _: &Request, _: Miss<'_>) -> SeamResult<Response> {
        Err(no_serving(&FileProjection::source()))
    }

    /// Absent naming the lockfile for every checkout, since a file has
    /// no lockfile
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    fn pinned(&self, _: &str) -> SeamResult<Vec<Pin>> {
        Err(no_lockfile(&FileProjection::source()))
    }

    /// None for every artifact, since a file has no manifest; it reads
    /// nothing
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    fn requires(&self, _: &Artifact) -> SeamResult<Vec<Requirement>> {
        Ok(Vec::new())
    }

    /// None for any range and any versions, since a file has no
    /// manifest to require a range
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    fn satisfying(&self, _: &Range, _: &[Version]) -> SeamResult<Vec<Version>> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;
    use timber_fakes::Alone;
    use timber_seams::{
        Artifact, ArtifactMeta, CacheEntry, Digest, Ecosystem, EcosystemName, OutputName, Pinned,
        Seam, SeamError, Why,
    };

    use super::*;

    /// An output named `site` whose one file holds `bytes`.
    fn site(dir: &TempDir, bytes: &[u8]) -> Output {
        let path = dir.path().join("site.tar");
        fs::write(&path, bytes).unwrap();
        Output {
            name: OutputName::new("site"),
            files: vec![path.display().to_string()],
        }
    }

    fn meta(version: &str) -> ArtifactMeta {
        ArtifactMeta::new(
            Ecosystem::new("file"),
            EcosystemName::new("site"),
            Version::new(version),
        )
        .unwrap()
    }

    fn b7e1() -> BuildId {
        BuildId::new("b7e1")
    }

    /// `output` packed at `b7e1` with `version`.
    fn pack(output: &Output, version: &str) -> SeamResult<Packed> {
        FileProjection.pack(output, &b7e1(), Some(&Alone::new(output, version).at()))
    }

    #[test]
    fn one_file_packs_as_its_own_bytes_named_by_the_output() {
        let dir = TempDir::new().unwrap();
        let packed = pack(&site(&dir, b"abc"), "1.4.0").unwrap();
        assert_eq!(
            packed,
            Packed {
                bytes: b"abc".to_vec(),
                meta: Some(meta("1.4.0")),
                same_again: true,
            }
        );
    }

    #[test]
    fn two_versions_pack_one_set_of_bytes() {
        let dir = TempDir::new().unwrap();
        let output = site(&dir, b"abc");
        let first = pack(&output, "1.4.0").unwrap();
        let second = pack(&output, "1.5.0-pre.1").unwrap();
        assert_eq!(Digest::of(&first.bytes), Digest::of(&second.bytes));
        assert_eq!(second.meta, Some(meta("1.5.0-pre.1")));
        assert!(first.same_again && second.same_again);
    }

    #[test]
    fn an_output_of_three_files_is_refused_naming_them() {
        let files = vec![
            "dist/a.html".into(),
            "dist/b.css".into(),
            "dist/c.js".into(),
        ];
        let output = Output {
            name: OutputName::new("site"),
            files,
        };
        match pack(&output, "1.4.0") {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.source, FileProjection::source());
                assert_eq!(r.why, Why::Said);
                assert_eq!(
                    r.said.as_deref(),
                    Some(
                        "the output site left 3 files, dist/a.html, dist/b.css, dist/c.js, \
                         and the file projection packs one"
                    )
                );
            }
            other => panic!("three files answered {other:?}"),
        }
        let none = Output {
            name: OutputName::new("site"),
            files: vec![],
        };
        assert!(matches!(
            pack(&none, "1.4.0"),
            Err(SeamError::Refused(r)) if r.said.as_deref().is_some_and(|s| s.contains("left no file"))
        ));
    }

    #[test]
    fn a_file_gone_is_unreadable_in_the_operating_systems_words() {
        let dir = TempDir::new().unwrap();
        let output = site(&dir, b"abc");
        fs::remove_file(&output.files[0]).unwrap();
        let words = fs::read(&output.files[0]).unwrap_err().to_string();
        match pack(&output, "1.4.0") {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source.seam, Seam::Projection);
                assert_eq!(u.what, output.files[0]);
                assert_eq!(u.said, Some(words));
            }
            other => panic!("a removed file answered {other:?}"),
        }
    }

    #[test]
    fn render_is_absent_and_writes_nothing_and_serve_absent_naming_serving() {
        let dir = TempDir::new().unwrap();
        let at = dir.path().join("layouts").join("file");
        let artifacts = [Artifact {
            digest: Digest::of(b"abc"),
            meta: meta("1.4.0"),
        }];
        let rendered = FileProjection.render(Contents::Artifacts(&artifacts), at.to_str().unwrap());
        assert_eq!(
            rendered,
            Err(SeamError::absent(
                &FileProjection::source(),
                "render of the file projection"
            ))
        );
        assert!(!at.exists(), "render wrote under {}", at.display());
        let layout = Layout {
            at: at.display().to_string(),
        };
        let asked = std::cell::Cell::new(0);
        for path in ["", "notes.txt", "notes.txt@1.4.0"] {
            let request = Request {
                method: "GET".into(),
                path: path.into(),
                base: "http://127.0.0.1:7420/o/r/file".into(),
            };
            let miss = |_: &Pinned| {
                asked.set(asked.get() + 1);
                Ok(())
            };
            assert_eq!(
                FileProjection.serve(&layout, &request, &miss),
                Err(SeamError::absent(&FileProjection::source(), "serving")),
                "{path}"
            );
        }
        assert_eq!(asked.get(), 0, "the core was asked for a version");
    }

    #[test]
    fn the_pins_of_a_checkout_are_absent_naming_the_lockfile() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("site.tar"), b"abc").unwrap();
        let absent = SeamError::absent(&FileProjection::source(), "lockfile");
        for checkout in [dir.path().to_path_buf(), dir.path().join("no checkout")] {
            assert_eq!(
                FileProjection.pinned(checkout.to_str().unwrap()),
                Err(absent.clone()),
                "the pins of {}",
                checkout.display()
            );
        }
        let held: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(held.len(), 1, "pinned wrote into the checkout");
    }

    #[test]
    fn what_an_artifact_requires_and_which_versions_satisfy_a_range_are_none() {
        let dir = TempDir::new().unwrap();
        let output = site(&dir, b"abc");
        let held = Artifact {
            digest: Digest::of(b"abc"),
            meta: meta("1.4.0"),
        };
        assert_eq!(FileProjection.requires(&held), Ok(vec![]));
        let versions = [Version::new("1.4.0"), Version::new("1.10.0")];
        assert_eq!(
            FileProjection.satisfying(&Range::new("^1.4"), &versions),
            Ok(vec![])
        );
        assert_eq!(fs::read(&output.files[0]).unwrap(), b"abc");
        let held: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(held.len(), 1, "requires or satisfying wrote");
    }

    #[test]
    fn a_cache_entry_is_absent_and_nothing_is_read_or_written() {
        let dir = TempDir::new().unwrap();
        let output = site(&dir, b"abc");
        fs::remove_file(&output.files[0]).unwrap();
        let absent = SeamError::absent(&FileProjection::source(), "cache entries");
        assert_eq!(
            FileProjection.pack(&output, &b7e1(), None),
            Err(absent.clone())
        );
        let at = dir.path().join("layouts").join("file");
        let entries = [CacheEntry {
            build: b7e1(),
            digest: Digest::of(b"abc"),
        }];
        assert_eq!(
            FileProjection.render(Contents::CacheEntries(&entries), at.to_str().unwrap()),
            Err(absent)
        );
        assert!(!at.exists(), "render wrote under {}", at.display());
    }
}
