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
    no_cache_entries, no_fetching, no_lockfile, no_serving, Artifact, BuildId, Contents, Fetched,
    Layout, Miss, Output, PackAt, Packed, Pin, Pinned, Projection, Range, Rendered, Request,
    Requirement, Response, Seam, SeamResult, Source, Upstream, Version,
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

    /// A layout of files fetches from no upstream, and reaches nothing
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    fn fetch(&self, _: &Upstream, _: &Pinned) -> SeamResult<Fetched> {
        Err(no_fetching(&FileProjection::source()))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;
    use timber_fakes::Alone;
    use timber_seams::{
        Artifact, ArtifactMeta, Digest, Ecosystem, EcosystemName, OutputName, Pinned, SeamError,
        Why,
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
}
