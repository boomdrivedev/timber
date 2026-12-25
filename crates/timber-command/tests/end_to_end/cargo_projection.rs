//! The Cargo projection over a scratch git repository holding a workspace
//! whose family crates inherit their version and depend on each other by
//! path, each packaging task's crate file made by cargo itself, cargo run
//! under a `CARGO_HOME` and `HOME` of each test's own: the projection
//! group run whole over it, its serve scenarios asking for a version's
//! crate as Cargo downloads one, and a pack leaving the checkout as it was
//! whatever cargo answers. What a pack writes into the manifests, and what
//! it refuses of a sibling or another component's crate, are the
//! projection's unit tests'. The rig serves a sparse upstream on the
//! loopback, so the group's fetch scenarios run over Cargo
//! (timber-reads-public-packages-through-a-pull-through-cache). Needs
//! cargo, so it is in the tools layer.

use crate::scratch;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use scratch::{sealed_cargo, Repo, Scratch};
use timber_command::profiles::projection::cargo::{CargoProjection, ECOSYSTEM};
use timber_command::profiles::store::layout::Layout;
use timber_conformance::seams::projection::{self, ProjectionRig, RigUpstream};
use timber_conformance::{run, Rig};
use timber_core::paths_hold;
use timber_fakes::FakeStore;
use timber_seams::{
    Artifact, ArtifactMeta, BuildId, Checksum, Component, ComponentName, Digest, Ecosystem,
    EcosystemName, Manifest, Output, OutputName, PackAt, Packed, Pinned, Projection, Range,
    Requirement, SeamError, SeamResult, Store, Upstream, Version,
};

use crate::upstream::Served;

/// The family crate packed, which depends by path on its sibling.
const CRATE: &str = "fam-a";

/// The served Cargo address of the family repository, which the
/// workspace's cargo configuration names `timber`.
const SERVED: &str = "sparse+http://127.0.0.1:7420/agentplot/family/cargo/";

/// The workspace's manifest, which holds the version its crates inherit.
const WORKSPACE: &str = "[workspace]\n\
resolver = \"2\"\n\
members = [\"crates/*\", \"base/*\"]\n\
\n\
[workspace.package]\n\
version = \"0.0.0\" # the tag's, written at publish\n\
edition = \"2021\"\n\
license = \"MIT\"\n";

/// The cargo configuration naming the registry `timber`.
fn config() -> String {
    format!("[registries.timber]\nindex = \"{SERVED}\"\n")
}

/// `fam-a`, inheriting its version and depending by path on `fam-b`.
const FAM_A: &str = "[package]\n\
name = \"fam-a\"\n\
version.workspace = true\n\
edition.workspace = true\n\
license.workspace = true\n\
description = \"a family crate\"\n\
\n\
[dependencies]\n\
fam-b = { path = \"../fam-b\", version = \"0.0.0\", registry = \"timber\" }\n";

const FAM_B: &str = "[package]\n\
name = \"fam-b\"\n\
version.workspace = true\n\
edition.workspace = true\n\
license.workspace = true\n\
description = \"a family crate\"\n";

const BASE_C: &str = "[package]\n\
name = \"base-c\"\n\
version = \"0.3.1\"\n\
edition = \"2021\"\n\
license = \"MIT\"\n\
description = \"a crate of another component\"\n";

const LIB: &str = "pub fn hello() -> &'static str {\n    \"hello\"\n}\n";

/// The workspace committed in a scratch repository, each crate's
/// packaging task's crate file made, and cargo sealed under a home of the
/// test's own.
struct Workspace {
    scratch: Scratch,
    cargo: PathBuf,
}

impl Workspace {
    /// The workspace of the component `fam`'s `fam-a` and `fam-b`, and of
    /// `base-c`, a crate of another component beside them.
    fn new() -> Workspace {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        repo.write("Cargo.toml", WORKSPACE);
        repo.write(".cargo/config.toml", &config());
        repo.write("crates/fam-a/Cargo.toml", FAM_A);
        repo.write("crates/fam-a/src/lib.rs", LIB);
        repo.write("crates/fam-b/Cargo.toml", FAM_B);
        repo.write("crates/fam-b/src/lib.rs", LIB);
        repo.write("base/base-c/Cargo.toml", BASE_C);
        repo.write("base/base-c/src/lib.rs", LIB);
        repo.commit("feat: the family crates");
        let cargo = sealed_cargo(&scratch.path());
        let workspace = Workspace { scratch, cargo };
        workspace.packaging_task();
        workspace
    }

    fn repo(&self) -> &Repo {
        &self.scratch.repo
    }

    fn projection(&self, store: Box<dyn Store>) -> CargoProjection {
        CargoProjection::new(&self.repo().path, store).cargo_program(&self.cargo)
    }

    /// The build's packaging task, stood in for: every crate of the
    /// workspace packed by cargo outside the tree, as a family repository's
    /// task leaves its crate files.
    fn packaging_task(&self) {
        let ran = Command::new(&self.cargo)
            .current_dir(&self.repo().path)
            .args([
                "package",
                "--workspace",
                "--no-verify",
                "--offline",
                "--exclude-lockfile",
                "--registry",
                "timber",
                "--target-dir",
            ])
            .arg(self.build())
            .output()
            .unwrap();
        assert!(
            ran.status.success(),
            "the packaging task failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
    }

    /// Where the packaging task builds, outside the tree.
    fn build(&self) -> PathBuf {
        self.scratch.path().join("build")
    }

    /// The output of `name`'s packaging task: the crate file it left.
    fn output_of(&self, name: &str) -> Output {
        let file = self.build().join(format!("package/{name}-0.0.0.crate"));
        Output {
            name: OutputName::new(name),
            files: vec![file.display().to_string()],
        }
    }

    /// The crate packed.
    fn output(&self) -> Output {
        self.output_of(CRATE)
    }

    /// The component `fam`, whose paths hold `crates/`, and the outputs
    /// it declares, `fam-a`'s and `fam-b`'s.
    fn fam(&self) -> (Component, Vec<Output>) {
        let outputs = vec![self.output(), self.output_of("fam-b")];
        let component = Component {
            name: ComponentName::new("fam"),
            outputs: outputs.iter().map(|o| o.name.clone()).collect(),
            paths: vec!["crates/".into()],
            prefix: "fam-v".into(),
        };
        (component, outputs)
    }

    /// `fam-a` packed at `version` by `projection`, as a publish of the
    /// component `fam` hands it.
    fn pack(&self, projection: &dyn Projection, version: &str) -> SeamResult<Packed> {
        let (component, outputs) = self.fam();
        let holds = paths_hold(&component.paths).unwrap();
        projection.pack(
            &self.output(),
            &BuildId::new("b7e1"),
            Some(&PackAt {
                version: &Version::new(version),
                component: &component,
                outputs: &outputs,
                holds: &holds,
            }),
        )
    }

    /// Every manifest of the workspace holds its committed bytes, and the
    /// tree holds nothing else.
    fn as_it_was(&self) {
        let repo = self.repo();
        let read = |file: &str| fs::read_to_string(repo.path.join(file)).unwrap();
        assert_eq!(read("Cargo.toml"), WORKSPACE);
        assert_eq!(read("crates/fam-a/Cargo.toml"), FAM_A);
        assert_eq!(read("crates/fam-b/Cargo.toml"), FAM_B);
        assert_eq!(read("base/base-c/Cargo.toml"), BASE_C);
        assert_eq!(repo.git(&["status", "--porcelain", "--ignored"]), "");
    }
}

/// A crate of `name` at `version` whose normalized manifest is
/// `manifest`, as `cargo package` lays one out, made in memory.
fn crate_of(name: &str, version: &str, manifest: &str) -> Vec<u8> {
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::default(),
    ));
    for (file, text) in [("Cargo.toml", manifest), ("src/lib.rs", LIB)] {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive
            .append_data(
                &mut header,
                format!("{name}-{version}/{file}"),
                text.as_bytes(),
            )
            .unwrap();
    }
    archive.into_inner().unwrap().finish().unwrap()
}

/// The workspace, a layout store beside it, and the projection of the
/// workspace reading crates from the store.
struct CargoRig {
    workspace: Workspace,
    layout: Layout,
    projection: CargoProjection,
    upstream: Served,
}

impl CargoRig {
    fn new() -> CargoRig {
        let workspace = Workspace::new();
        let layout = Layout::create(workspace.scratch.path().join("layout")).unwrap();
        let projection = workspace.projection(Box::new(layout.clone()));
        CargoRig {
            workspace,
            layout,
            projection,
            upstream: Served::start(),
        }
    }
}

impl Rig for CargoRig {
    fn profile(&self) -> String {
        ECOSYSTEM.into()
    }
}

impl ProjectionRig for CargoRig {
    fn fetches(&self) -> bool {
        true
    }

    /// A sparse index on the loopback whose `config.json` names a `dl`
    /// with no marker, and whose index file of `left-pad` holds a line of
    /// 1.3.0 alone, its crate's checksum; 9.9.9 it holds not.
    fn upstream(&self) -> RigUpstream {
        let bytes = b"the crate of left-pad 1.3.0".to_vec();
        let cksum = Digest::of(&bytes).hex().to_string();
        let origin = self.upstream.address();
        self.upstream.serve(
            "/index/config.json",
            serde_json::to_vec(&serde_json::json!({ "dl": format!("{origin}/api/v1/crates") }))
                .unwrap(),
        );
        self.upstream.serve(
            "/index/le/ft/left-pad",
            serde_json::json!({
                "name": "left-pad", "vers": "1.3.0", "deps": [], "cksum": cksum,
                "features": {}, "yanked": false,
            })
            .to_string(),
        );
        let path = "/api/v1/crates/left-pad/1.3.0/download";
        self.upstream.serve(path, bytes.clone());
        let pin = |version: &str| Pinned {
            name: EcosystemName::new("left-pad"),
            version: Version::new(version),
        };
        RigUpstream {
            upstream: Upstream::new(format!("sparse+{origin}/index/")),
            ecosystem: Ecosystem::new(ECOSYSTEM),
            held: pin("1.3.0"),
            bytes,
            address: format!("{origin}{path}"),
            checksum: Checksum::Sha256(cksum),
            lacked: pin("9.9.9"),
        }
    }

    fn upstream_down(&self) {
        self.upstream.down();
    }

    fn projection(&self) -> &dyn Projection {
        &self.projection
    }

    fn output(&self) -> Output {
        self.workspace.output()
    }

    /// The component `fam`, declaring both crates' packaging outputs.
    fn component(&self) -> (Component, Vec<Output>) {
        self.workspace.fam()
    }

    /// The crate packed at `1.0.0`, `1.1.0` and on, each put in the layout
    /// store as a publish puts an artifact: its bytes, then a manifest
    /// naming them as its one layer.
    fn artifacts(&self, n: usize) -> Vec<Artifact> {
        (0..n)
            .map(|i| {
                let version = Version::new(format!("1.{i}.0"));
                let packed = self
                    .workspace
                    .pack(&self.projection, version.as_str())
                    .unwrap();
                let meta = packed.meta.unwrap();
                let layer = self.layout.put_bytes(&packed.bytes).unwrap().digest;
                let digest = self
                    .layout
                    .put_artifact(&Manifest::Artifact {
                        meta: meta.clone(),
                        layers: vec![layer],
                    })
                    .unwrap()
                    .digest;
                Artifact { digest, meta }
            })
            .collect()
    }

    /// Cargo reads its registry from the host's serving process
    /// (sync-renders-each-ecosystems-own-layout-under-the-policy).
    fn serves(&self) -> bool {
        true
    }

    /// Cargo's download of the crate `meta` names, as `config.json`'s
    /// `dl` spells it below the layout's base.
    fn request(&self, meta: &ArtifactMeta) -> String {
        format!("crates/{}/{}/download", meta.name(), meta.version())
    }

    fn caches(&self) -> bool {
        false
    }

    fn has_lockfile(&self) -> bool {
        true
    }

    /// A consumer's checkout beside the workspace, its `Cargo.lock`
    /// pinning a family crate from the served address, a crate of
    /// crates.io and its own package, where `lockfile`.
    fn checkout(&self, lockfile: bool) -> (String, Vec<Pinned>) {
        let at = self.workspace.scratch.path().join("consumer");
        fs::create_dir_all(&at).unwrap();
        let pin = |name: &str, version: &str| Pinned {
            name: EcosystemName::new(name),
            version: Version::new(version),
        };
        let pins = if lockfile {
            fs::write(
                at.join("Cargo.lock"),
                format!(
                    "version = 4\n\n\
                     [[package]]\nname = \"consumer\"\nversion = \"0.1.0\"\n\n\
                     [[package]]\nname = \"fam-lib\"\nversion = \"1.1.0\"\n\
                     source = \"{SERVED}\"\n\n\
                     [[package]]\nname = \"serde\"\nversion = \"1.0.228\"\n\
                     source = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
                ),
            )
            .unwrap();
            vec![pin("fam-lib", "1.1.0"), pin("serde", "1.0.228")]
        } else {
            Vec::new()
        };
        (at.display().to_string(), pins)
    }

    fn has_manifest(&self) -> bool {
        true
    }

    /// A crate held in the layout store requiring two family crates at the
    /// served address, beside one of crates.io and a dev dependency.
    fn held(&self) -> (Artifact, Vec<Requirement>) {
        let manifest = format!(
            "[package]\nname = \"fam-app\"\nversion = \"2.0.0\"\n\n\
             [dependencies.fam-lib]\nversion = \"^1.1\"\nregistry-index = \"{SERVED}\"\n\n\
             [dependencies.serde]\nversion = \"1\"\n\n\
             [dev-dependencies.fam-test]\nversion = \"1\"\nregistry-index = \"{SERVED}\"\n\n\
             [build-dependencies.fam-build]\nversion = \"0.3\"\n\
             registry-index = \"{SERVED}\"\n"
        );
        let bytes = crate_of("fam-app", "2.0.0", &manifest);
        let layer = self.layout.put_bytes(&bytes).unwrap().digest;
        let meta = ArtifactMeta::new(
            Ecosystem::new(ECOSYSTEM),
            EcosystemName::new("fam-app"),
            Version::new("2.0.0"),
        )
        .unwrap();
        let digest = self
            .layout
            .put_artifact(&Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer],
            })
            .unwrap()
            .digest;
        let requirement = |name: &str, range: &str| Requirement {
            name: EcosystemName::new(name),
            range: Range::new(range),
        };
        (
            Artifact { digest, meta },
            vec![
                requirement("fam-lib", "^1.1"),
                requirement("fam-build", "0.3"),
            ],
        )
    }

    /// The range `1`, satisfied by three of the versions listed, newest
    /// first by Cargo's order, which is neither the order listed nor the
    /// spelling's.
    fn ranged(&self) -> (Range, Vec<Version>, Vec<Version>) {
        let versions = |texts: &[&str]| texts.iter().map(|v| Version::new(*v)).collect();
        (
            Range::new("1"),
            versions(&["1.2.0", "2.0.0", "1.10.0", "1.5.0-rc.1", "1.9.0"]),
            versions(&["1.10.0", "1.9.0", "1.2.0"]),
        )
    }

    /// The cargo the projection runs removed, and the operating system's
    /// words for running it.
    fn unreachable(&self) -> String {
        let cargo = &self.workspace.cargo;
        fs::remove_file(cargo).unwrap();
        std::process::Command::new(cargo)
            .spawn()
            .unwrap_err()
            .to_string()
    }
}

/// The scenarios a projection that packs no cache entries, and whose
/// ecosystem has a manifest, is not held to, by the group's own word.
const CACHE: [&str; 3] = [
    "a cache entry packed with no version",
    "a layout of the build identities given",
    "no manifest, none",
];

#[test]
fn every_scenario_of_the_projection_group_over_the_cargo_projection() {
    let scenarios = projection::scenarios();
    let report = run(projection::GROUP, &scenarios, &|| Box::new(CargoRig::new()));
    assert_eq!(
        (report.profile.as_str(), report.ran),
        (ECOSYSTEM, scenarios.len())
    );
    report.assert();
    let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(inapplicable, CACHE, "{report}");
}

// Requirement: A crate packed by Cargo's own packager, and a pack leaves
// the checkout as it was

/// A pack writes the version into the workspace's manifests for cargo
/// alone, and writes each one back whatever cargo answers: a crate packed
/// at a version cargo takes, and one at a version cargo refuses, which is
/// unreadable in cargo's words, each leave the checkout as it was. What
/// the pack writes into the manifests is the projection's unit tests',
/// and a consumer's cargo building from the crates it packed
/// `cargo_served.rs`'s.
#[test]
fn a_pack_leaves_the_checkout_as_it_was_whatever_cargo_answers() {
    let workspace = Workspace::new();
    let projection = workspace.projection(Box::new(FakeStore::new()));
    let packed = workspace.pack(&projection, "1.4.0").unwrap();
    assert_eq!(
        packed.meta,
        Some(
            ArtifactMeta::new(
                Ecosystem::new(ECOSYSTEM),
                EcosystemName::new(CRATE),
                Version::new("1.4.0"),
            )
            .unwrap()
        )
    );
    assert!(packed.same_again);
    workspace.as_it_was();

    match workspace.pack(&projection, "not.a.version") {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, CargoProjection::source());
            assert!(
                u.what.contains(" package --no-verify --allow-dirty"),
                "{u:?}"
            );
            let said = u.said.unwrap();
            assert!(said.contains("error"), "{said}");
        }
        other => panic!("answered {other:?}"),
    }
    workspace.as_it_was();
}
