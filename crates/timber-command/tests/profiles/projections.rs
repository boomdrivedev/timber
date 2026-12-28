//! The conformance suite's projection group over the file and image
//! projections, each output a file in a temporary directory of its own.
//!
//! Only the group's pack scenarios run, the scenario of a projection that
//! packs no cache entries, which neither does, the pinned scenarios,
//! whose lockfile one is not applicable, since neither ecosystem has a
//! lockfile, and the manifest scenarios, whose two of a manifest are not
//! applicable beside it, since neither ecosystem has a manifest either;
//! and the serve scenarios, each not applicable, since both ecosystems'
//! clients read files. Neither projection renders yet, so the render
//! scenarios are not run over them: a departure from the rule that every
//! profile passes the one suite
//! (every-profile-passes-the-one-conformance-suite). It ends once the
//! file and image projections render under a policy into a consumer's
//! layout.

use crate::fixtures;

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;
use timber_command::profiles::projection::file::FileProjection;
use timber_command::profiles::projection::image::ImageProjection;
use timber_conformance::seams::projection::{self, ProjectionRig};
use timber_conformance::{run, Rig, Scenario};
use timber_seams::{
    Artifact, ArtifactMeta, Digest, Ecosystem, EcosystemName, Output, OutputName, Pinned,
    Projection, Range, Requirement, Version,
};

/// The scenarios of pack, the only operation these projections build,
/// of a projection that packs no cache entries, of pinned, of requires
/// and satisfying, of serve, and of fetch.
const PACK: [&str; 15] = [
    "packed the same again",
    "a projection that cannot be reached",
    "a projection that packs no cache entries",
    "pinned as the lockfile spells it",
    "no lockfile, absent",
    "required as the manifest spells it",
    "satisfied by the ecosystem's own ordering",
    "no manifest, none",
    "a version held, served",
    "a version lacked, asked of the core",
    "a refusal in the response",
    "one base, two places",
    "a version the upstream holds, fetched",
    "a version the upstream lacks, absent",
    "an upstream that answers an error, unreadable",
];

/// What the group's report names not applicable over a projection whose
/// ecosystem has no lockfile and no manifest, whose clients read files,
/// and which fetches from no upstream.
const NO_LOCKFILE_OR_MANIFEST: [(&str, &str); 10] = [
    (
        "pinned as the lockfile spells it",
        "the ecosystem has no lockfile",
    ),
    (
        "required as the manifest spells it",
        "the ecosystem has no manifest",
    ),
    (
        "satisfied by the ecosystem's own ordering",
        "the ecosystem has no manifest",
    ),
    (
        "a version held, served",
        "the ecosystem's clients read files",
    ),
    (
        "a version lacked, asked of the core",
        "the ecosystem's clients read files",
    ),
    (
        "a refusal in the response",
        "the ecosystem's clients read files",
    ),
    ("one base, two places", "the ecosystem's clients read files"),
    (
        "a version the upstream holds, fetched",
        "the projection fetches from no upstream",
    ),
    (
        "a version the upstream lacks, absent",
        "the projection fetches from no upstream",
    ),
    (
        "an upstream that answers an error, unreadable",
        "the projection fetches from no upstream",
    ),
];

fn pack_scenarios() -> Vec<Scenario<dyn ProjectionRig>> {
    projection::scenarios()
        .into_iter()
        .filter(|s| PACK.contains(&s.name))
        .collect()
}

/// A projection, and the one file of the output it packs.
struct FileRig {
    dir: TempDir,
    path: PathBuf,
    ecosystem: &'static str,
    projection: Box<dyn Projection>,
}

impl FileRig {
    fn new(ecosystem: &'static str, bytes: &[u8], projection: Box<dyn Projection>) -> FileRig {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("output");
        fs::write(&path, bytes).unwrap();
        FileRig {
            dir,
            path,
            ecosystem,
            projection,
        }
    }

    fn file() -> FileRig {
        FileRig::new("file", b"<p>hello</p>", Box::new(FileProjection))
    }

    fn image() -> FileRig {
        FileRig::new(
            "image",
            &fixtures::image::archive(),
            Box::new(ImageProjection),
        )
    }
}

impl Rig for FileRig {
    fn profile(&self) -> String {
        self.ecosystem.into()
    }
}

impl ProjectionRig for FileRig {
    fn projection(&self) -> &dyn Projection {
        self.projection.as_ref()
    }

    fn output(&self) -> Output {
        Output {
            name: OutputName::new("site"),
            files: vec![self.path.display().to_string()],
        }
    }

    fn artifacts(&self, n: usize) -> Vec<Artifact> {
        (0..n)
            .map(|i| Artifact {
                digest: Digest::of(format!("site 1.{i}.0").as_bytes()),
                meta: ArtifactMeta::new(
                    Ecosystem::new(self.ecosystem),
                    EcosystemName::new("site"),
                    Version::new(format!("1.{i}.0")),
                )
                .unwrap(),
            })
            .collect()
    }

    fn has_manifest(&self) -> bool {
        false
    }

    /// An artifact of the ecosystem, which requires nothing, since the
    /// ecosystem has no manifest.
    fn held(&self) -> (Artifact, Vec<Requirement>) {
        (self.artifacts(1).remove(0), Vec::new())
    }

    /// None: the ecosystem has no manifest to spell a range in.
    fn ranged(&self) -> (Range, Vec<Version>, Vec<Version>) {
        (Range::new(""), Vec::new(), Vec::new())
    }

    fn serves(&self) -> bool {
        false
    }

    fn caches(&self) -> bool {
        false
    }

    fn has_lockfile(&self) -> bool {
        false
    }

    /// The output's directory, which holds no lockfile of any ecosystem.
    fn checkout(&self, _: bool) -> (String, Vec<Pinned>) {
        (self.dir.path().display().to_string(), Vec::new())
    }

    /// The output's file removed, and the operating system's words for
    /// reading it.
    fn unreachable(&self) -> String {
        fs::remove_file(&self.path).unwrap();
        fs::read(&self.path).unwrap_err().to_string()
    }
}

#[test]
fn the_pack_scenarios_over_the_file_projection() {
    let report = run(projection::GROUP, &pack_scenarios(), &|| {
        Box::new(FileRig::file())
    });
    assert_eq!((report.profile.as_str(), report.ran), ("file", PACK.len()));
    report.assert();
    let inapplicable: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(inapplicable, NO_LOCKFILE_OR_MANIFEST, "{report}");
}

#[test]
fn the_pack_scenarios_over_the_image_projection() {
    let report = run(projection::GROUP, &pack_scenarios(), &|| {
        Box::new(FileRig::image())
    });
    assert_eq!((report.profile.as_str(), report.ran), ("image", PACK.len()));
    report.assert();
    let inapplicable: Vec<(&str, &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect();
    assert_eq!(inapplicable, NO_LOCKFILE_OR_MANIFEST, "{report}");
}
