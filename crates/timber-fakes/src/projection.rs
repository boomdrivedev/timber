//! The fake projection: its ecosystem, the name each output takes,
//! whether it packs cache entries, whether it serves, the build
//! identities it holds no archive for, the pins of each checkout's
//! lockfile and the ranges its manifest declares, what the manifest of
//! each artifact, by digest, requires, and the versions a test says
//! satisfy a range. A pack is the canonical JSON of what it was given,
//! read from no disk; a render writes nothing and keeps the place and the
//! artifacts it was given; serve answers a request `<name>@<version>`
//! from the last render at the layout's place, asking the core for a
//! version it lacks
//! (sync-renders-each-ecosystems-own-layout-under-the-policy); pinned
//! reads no checkout and requires no bytes. satisfying answers, for a
//! range a test set, those of the versions asked that the test named, in
//! the order it named them, newest first; for any other range it keeps
//! the versions the range matches and orders them newest first by
//! Semantic Versioning, so a test can list versions out of order and get
//! the newest that fits
//! (the-core-closes-a-layout-through-the-projection-and-the-store). fetch
//! answers, for an upstream and a pin, the bytes, the address and the
//! checksum a test set for that upstream's version, as set even where
//! they disagree, reaching nothing outside the process, and absent naming
//! the name, the version and the upstream for a version set none
//! (timber-reads-public-packages-through-a-pull-through-cache).

use std::collections::{BTreeMap, BTreeSet};
use std::slice;

use serde_json::json;
use timber_seams::{
    canonical, no_cache_entries, no_lockfile, no_serving, Artifact, ArtifactMeta, BuildId,
    Checksum, Component, ComponentName, Contents, Digest, Ecosystem, EcosystemName, Fetched, Holds,
    Layout, Miss, Output, OutputName, PackAt, Packed, Pin, Pinned, Projection, Range, Rendered,
    Request, Requirement, Response, Seam, SeamError, SeamResult, Upstream, Version, Why,
};

use crate::Fake;

/// The fake projection's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionOp {
    Pack,
    Render,
    Serve,
    Pinned,
    Requires,
    Satisfying,
    Fetch,
}

/// The projection's ecosystem, the names outputs take in it, whether its
/// packing is the same twice, whether it packs cache entries, whether it
/// serves, the build identities it holds no archive for, the pins of each
/// checkout holding a lockfile and the ranges of each checkout's
/// manifest, what each artifact's manifest requires, by its digest, the
/// versions satisfying each range a test set, newest first, each render
/// of artifacts, each request served and each version asked of the core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionState {
    ecosystem: Ecosystem,
    names: BTreeMap<OutputName, EcosystemName>,
    unsteady: bool,
    caches: bool,
    serves: bool,
    no_archive: BTreeSet<BuildId>,
    packs: u64,
    lockfiles: BTreeMap<String, Vec<Pinned>>,
    ranges: BTreeMap<String, Vec<Requirement>>,
    manifests: BTreeMap<Digest, Vec<Requirement>>,
    satisfied: BTreeMap<Range, Vec<Version>>,
    probes: Vec<String>,
    renders: Vec<(String, Vec<Artifact>)>,
    requests: Vec<Request>,
    misses: Vec<Pinned>,
    upstreams: BTreeMap<(Upstream, Pinned), Upstreamed>,
    fetches: Vec<(Upstream, Pinned)>,
}

/// What a test set an upstream to serve for one version: its bytes, the
/// address they are read from and the checksum the upstream gives.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Upstreamed {
    bytes: Vec<u8>,
    address: String,
    checksum: Checksum,
}

impl ProjectionState {
    /// The metadata of `pin`'s artifact in the last render at `at`, none
    /// where that render holds no such version or nothing was rendered
    /// there.
    fn held(&self, at: &str, pin: &Pinned) -> Option<ArtifactMeta> {
        let (_, artifacts) = self.renders.iter().rev().find(|(place, _)| place == at)?;
        artifacts
            .iter()
            .find(|a| a.meta.name() == &pin.name && a.meta.version() == &pin.version)
            .map(|a| a.meta.clone())
    }
}

/// The version a served request's path names, `<name>/<version>`, split
/// at its last `/`, so a scoped name keeps its own; none where it names
/// none.
fn named_in(path: &str) -> Option<Pinned> {
    let (name, version) = path.rsplit_once('/')?;
    (!name.is_empty() && !version.is_empty()).then(|| Pinned {
        name: EcosystemName::new(name),
        version: Version::new(version),
    })
}

/// A response whose body is `words`, with `status`.
fn words(status: u16, words: String) -> Response {
    Response {
        status,
        content_type: "text/plain; charset=utf-8".into(),
        body: words.into_bytes(),
    }
}

/// A projection in memory.
pub type FakeProjection = Fake<ProjectionState, ProjectionOp>;

impl FakeProjection {
    /// A projection of `ecosystem` that packs cache entries, in which each
    /// output takes its own name until [`FakeProjection::named`] gives it
    /// another.
    pub fn new(ecosystem: Ecosystem) -> Self {
        Fake::with(
            Seam::Projection,
            ProjectionState {
                ecosystem,
                names: BTreeMap::new(),
                unsteady: false,
                caches: true,
                serves: true,
                no_archive: BTreeSet::new(),
                packs: 0,
                lockfiles: BTreeMap::new(),
                ranges: BTreeMap::new(),
                manifests: BTreeMap::new(),
                satisfied: BTreeMap::new(),
                probes: Vec::new(),
                renders: Vec::new(),
                requests: Vec::new(),
                misses: Vec::new(),
                upstreams: BTreeMap::new(),
                fetches: Vec::new(),
            },
        )
    }

    /// `upstream` serves `pin`'s version as `bytes`, read from `address`,
    /// and gives `checksum` for them, as set even where the checksum is
    /// not the bytes', so the core can refuse naming both
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    pub fn upstream_serves(
        &self,
        upstream: &Upstream,
        pin: &Pinned,
        bytes: &[u8],
        address: &str,
        checksum: Checksum,
    ) {
        self.state().upstreams.insert(
            (upstream.clone(), pin.clone()),
            Upstreamed {
                bytes: bytes.to_vec(),
                address: address.to_string(),
                checksum,
            },
        );
    }

    /// Each fetch asked, in order: the upstream and the pin it was given.
    pub fn fetches(&self) -> Vec<(Upstream, Pinned)> {
        self.state().fetches.clone()
    }

    /// `output` takes `name` in the ecosystem.
    pub fn named(&self, output: &OutputName, name: EcosystemName) {
        self.state().names.insert(output.clone(), name);
    }

    /// Every pack from now differs from the last, and says it cannot
    /// promise the same bytes.
    pub fn unsteady(&self) {
        self.state().unsteady = true;
    }

    /// From now a projection that packs no cache entries, whose pack
    /// with no version and render of cache entries answer absent.
    pub fn packs_no_cache_entries(&self) {
        self.state().caches = false;
    }

    /// From now a projection whose ecosystem's clients read files,
    /// whose serve answers absent naming serving for every request and
    /// asks the core nothing
    /// (sync-renders-each-ecosystems-own-layout-under-the-policy).
    pub fn serves_none(&self) {
        self.state().serves = false;
    }

    /// Every request asked of serve, in order
    /// (sync-renders-each-ecosystems-own-layout-under-the-policy).
    pub fn requests(&self) -> Vec<Request> {
        self.state().requests.clone()
    }

    /// Every version serve asked of the core, in order.
    pub fn misses(&self) -> Vec<Pinned> {
        self.state().misses.clone()
    }

    /// Whether the projection packs cache entries.
    pub fn caches(&self) -> bool {
        self.state().caches
    }

    /// From now a pack with no version at `build` answers absent naming
    /// the archive it looked for, as a projection does on a host the
    /// build left no archive on.
    pub fn no_archive(&self, build: &BuildId) {
        self.state().no_archive.insert(build.clone());
    }

    /// The checkout at `checkout` holds the ecosystem's lockfile,
    /// pinning `pins` in the order given; every other checkout holds
    /// none
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    pub fn lockfile(&self, checkout: &str, pins: &[Pinned]) {
        self.state()
            .lockfiles
            .insert(checkout.to_string(), pins.to_vec());
    }

    /// The manifest of the checkout at `checkout` declares `ranges` for
    /// names no lockfile pins yet, answered after its pins in the order
    /// given; a checkout with ranges and no lockfile answers its ranges
    /// alone
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    pub fn ranges(&self, checkout: &str, ranges: &[Requirement]) {
        self.state()
            .ranges
            .insert(checkout.to_string(), ranges.to_vec());
    }

    /// `newest_first` are the versions that satisfy `range`, in the
    /// ecosystem's order newest first, whatever their spelling; a
    /// version asked and not among them satisfies it not
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    pub fn satisfied(&self, range: &Range, newest_first: &[Version]) {
        self.state()
            .satisfied
            .insert(range.clone(), newest_first.to_vec());
    }

    /// The manifest of the artifact at `digest` requires
    /// `requirements`, answered in the order given; every other
    /// artifact's manifest is one the fake cannot find
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    pub fn manifest(&self, digest: &Digest, requirements: &[Requirement]) {
        self.state()
            .manifests
            .insert(digest.clone(), requirements.to_vec());
    }

    /// From now each pack given what it is packed at records, beside
    /// the component and the outputs it was given, what `holds`
    /// answered for each of `paths`
    /// (a-version-belongs-to-a-declared-component).
    pub fn probe(&self, paths: &[&str]) {
        self.state().probes = paths.iter().map(|p| p.to_string()).collect();
    }

    /// Each render of artifacts answered, in order: the place it was
    /// asked at and the artifacts it was given.
    pub fn renders(&self) -> Vec<(String, Vec<Artifact>)> {
        self.state().renders.clone()
    }
}

/// What a test packs one output at: a version, and a component of that
/// output alone, named by it, whose paths hold every path of the
/// repository.
pub struct Alone {
    version: Version,
    component: Component,
    output: Output,
}

impl Alone {
    pub fn new(output: &Output, version: &str) -> Alone {
        Alone {
            version: Version::new(version),
            component: Component {
                name: ComponentName::new(output.name.as_str()),
                outputs: vec![output.name.clone()],
                paths: vec!["**".into()],
                prefix: format!("{}-v", output.name),
            },
            output: output.clone(),
        }
    }

    /// What the output is packed at.
    pub fn at(&self) -> PackAt<'_> {
        PackAt {
            version: &self.version,
            component: &self.component,
            outputs: slice::from_ref(&self.output),
            holds: &every,
        }
    }
}

fn every(_: &str) -> bool {
    true
}

impl Projection for FakeProjection {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        let probes = self.state().probes.clone();
        let given = json!({
            "output": output,
            "build": at,
            "version": version.map(|v| v.version),
            "component": version.map(|v| v.component),
            "outputs": version.map(|v| v.outputs),
            "holds": version.map(|v| {
                probes
                    .iter()
                    .map(|p| (p.clone(), (v.holds)(p)))
                    .collect::<BTreeMap<_, _>>()
            }),
        });
        let version = version.map(|v| v.version);
        self.ask(
            ProjectionOp::Pack,
            given,
            format!("output {}", output.name),
            |s, source| {
                let Some(version) = version else {
                    if !s.caches {
                        return Err(no_cache_entries(source));
                    }
                    if s.no_archive.contains(at) {
                        return Err(SeamError::absent(source, format!("the archive of {at}")));
                    }
                    s.packs += 1;
                    let pack = s.unsteady.then_some(s.packs);
                    let bytes = canonical(&json!({
                        "build": at,
                        "output": output.name,
                        "files": output.files,
                        "pack": pack,
                    }));
                    return Ok(Packed {
                        bytes,
                        meta: None,
                        same_again: !s.unsteady,
                    });
                };
                let name = s
                    .names
                    .get(&output.name)
                    .cloned()
                    .unwrap_or_else(|| EcosystemName::new(output.name.as_str()));
                let meta = ArtifactMeta::new(s.ecosystem.clone(), name, version.clone())
                    .map_err(|bad| SeamError::refused(source, Why::Said, Some(bad.to_string())))?;
                s.packs += 1;
                let pack = s.unsteady.then_some(s.packs);
                let bytes = canonical(&json!({
                    "ecosystem": meta.ecosystem(),
                    "name": meta.name(),
                    "version": meta.version(),
                    "output": output.name,
                    "files": output.files,
                    "pack": pack,
                }));
                Ok(Packed {
                    bytes,
                    meta: Some(meta),
                    same_again: !s.unsteady,
                })
            },
        )
    }

    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        let given = json!({ "contents": contents, "at": at });
        self.ask(
            ProjectionOp::Render,
            given,
            format!("the layout at {at}"),
            |s, source| {
                let holds = match contents {
                    Contents::Artifacts(artifacts) => {
                        s.renders.push((at.to_string(), artifacts.to_vec()));
                        Holds::Versions(artifacts.iter().map(|a| a.meta.clone()).collect())
                    }
                    Contents::CacheEntries(_) if !s.caches => return Err(no_cache_entries(source)),
                    Contents::CacheEntries(entries) => {
                        Holds::BuildIds(entries.iter().map(|e| e.build.clone()).collect())
                    }
                };
                Ok(Rendered {
                    layout: Layout { at: at.to_string() },
                    holds,
                })
            },
        )
    }

    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response> {
        let given = json!({ "layout": layout, "request": request });
        let asked = named_in(&request.path);
        // The core is asked with the fake let go, since the core renders
        // the version it holds into this same fake.
        let lacked = {
            let mut s = self.state();
            s.requests.push(request.clone());
            let lacked = asked
                .as_ref()
                .filter(|pin| s.serves && s.held(&layout.at, pin).is_none())
                .cloned();
            s.misses.extend(lacked.clone());
            lacked
        };
        let missed = lacked.map(|pin| miss(&pin));
        self.ask(
            ProjectionOp::Serve,
            given,
            format!("the layout at {}", layout.at),
            |s, source| {
                if !s.serves {
                    return Err(no_serving(source));
                }
                let Some(pin) = asked else {
                    return Ok(words(404, format!("{} names no version", request.path)));
                };
                match missed {
                    Some(Err(not @ SeamError::Absent(_))) => {
                        return Ok(words(404, not.to_string()))
                    }
                    Some(Err(not @ SeamError::Refused(_))) => {
                        return Ok(words(403, not.to_string()))
                    }
                    Some(Err(not)) => return Ok(words(502, not.to_string())),
                    Some(Ok(())) | None => {}
                }
                let meta = match s.held(&layout.at, &pin) {
                    Some(meta) => meta,
                    None => ArtifactMeta::new(s.ecosystem.clone(), pin.name, pin.version).map_err(
                        |bad| SeamError::refused(source, Why::Said, Some(bad.to_string())),
                    )?,
                };
                Ok(Response {
                    status: 200,
                    content_type: "application/json".into(),
                    body: canonical(&meta),
                })
            },
        )
    }

    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>> {
        let given = json!({ "checkout": checkout });
        self.ask(
            ProjectionOp::Pinned,
            given,
            format!("the lockfile of {checkout}"),
            |s, source| {
                let pins = s.lockfiles.get(checkout);
                let ranges = s.ranges.get(checkout);
                if pins.is_none() && ranges.is_none() {
                    return Err(no_lockfile(source));
                }
                let pins = pins.into_iter().flatten().cloned().map(Pin::Version);
                let ranges = ranges.into_iter().flatten().cloned().map(Pin::Range);
                Ok(pins.chain(ranges).collect())
            },
        )
    }

    fn requires(&self, held: &Artifact) -> SeamResult<Vec<Requirement>> {
        let given = json!({ "held": held });
        let manifest = format!(
            "the manifest of {}@{}",
            held.meta.name(),
            held.meta.version()
        );
        self.ask(
            ProjectionOp::Requires,
            given,
            manifest.clone(),
            |s, source| {
                s.manifests
                    .get(&held.digest)
                    .cloned()
                    .ok_or_else(|| SeamError::absent(source, manifest))
            },
        )
    }

    fn satisfying(&self, range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>> {
        let given = json!({ "range": range, "versions": versions });
        self.ask(
            ProjectionOp::Satisfying,
            given,
            format!("the versions satisfying {range}"),
            |s, source| {
                if let Some(newest_first) = s.satisfied.get(range) {
                    return Ok(newest_first
                        .iter()
                        .filter(|v| versions.contains(v))
                        .cloned()
                        .collect());
                }
                let req = semver::VersionReq::parse(range.as_str())
                    .map_err(|e| SeamError::refused(source, Why::Said, Some(e.to_string())))?;
                let mut kept: Vec<(semver::Version, &Version)> = versions
                    .iter()
                    .filter_map(|v| semver::Version::parse(v.as_str()).ok().map(|p| (p, v)))
                    .filter(|(p, _)| req.matches(p))
                    .collect();
                kept.sort_by(|(a, _), (b, _)| b.cmp_precedence(a));
                Ok(kept.into_iter().map(|(_, v)| v.clone()).collect())
            },
        )
    }

    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        let given = json!({ "upstream": upstream, "pin": pin });
        self.state().fetches.push((upstream.clone(), pin.clone()));
        self.ask(
            ProjectionOp::Fetch,
            given,
            format!("{}@{} from {upstream}", pin.name, pin.version),
            |s, source| {
                let served = s
                    .upstreams
                    .get(&(upstream.clone(), pin.clone()))
                    .cloned()
                    .ok_or_else(|| {
                        SeamError::absent(
                            source,
                            format!("{}@{} at the upstream {upstream}", pin.name, pin.version),
                        )
                    })?;
                let meta =
                    ArtifactMeta::new(s.ecosystem.clone(), pin.name.clone(), pin.version.clone())
                        .map_err(|e| SeamError::refused(source, Why::Said, Some(e.to_string())))?;
                Ok(Fetched {
                    bytes: served.bytes,
                    address: served.address,
                    checksum: served.checksum,
                    meta,
                })
            },
        )
    }
}
