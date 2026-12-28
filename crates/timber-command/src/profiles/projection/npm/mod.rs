//! The projection for npm: a package packed by npm's own packager, a
//! lockfile's pins and a manifest's family ranges read as npm spells
//! them, what a held package requires of the family, a registry read
//! layout of tarballs and packuments, and npm's registry protocol served
//! from that layout
//! (sync-renders-each-ecosystems-own-layout-under-the-policy,
//! the-core-closes-a-layout-through-the-projection-and-the-store). It
//! names npm and nothing else, and reaches the store only through the
//! store seam it is handed (the-core-names-no-outside-system,
//! each-seam-is-reached-through-one-interface).

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use timber_seams::{
    no_cache_entries, no_lockfile, Artifact, BuildId, Contents, EcosystemName, Fetched, Layout,
    Miss, Output, PackAt, Packed, Pin, Pinned, Projection, Range, Rendered, Request, Requirement,
    Response, Seam, SeamError, SeamResult, Source, Store, Upstream, Version,
};

mod declared;
mod family;
mod fetch;
#[cfg(test)]
mod fixture;
mod layout;
mod lockfile;
mod pack;
mod serve;
mod tarball;
#[cfg(test)]
mod tests;

/// The ecosystem this projection packs in, as the bindings bind it.
pub const ECOSYSTEM: &str = "npm";

/// The npm projection of one checkout: the checkout whose `.npmrc` names
/// the family, the store it reads tarballs through, and the host's
/// serving process's address, which a family scope's registry begins
/// with.
pub struct NpmProjection {
    root: PathBuf,
    store: Box<dyn Store>,
    origin: String,
    path: Option<OsString>,
}

impl NpmProjection {
    /// The projection of the checkout at `root`, reading tarballs through
    /// `store`, its family the scopes the checkout's `.npmrc` sends to
    /// `origin`, the host's serving process.
    pub fn new(
        root: impl Into<PathBuf>,
        store: Box<dyn Store>,
        origin: impl Into<String>,
    ) -> NpmProjection {
        NpmProjection {
            root: root.into(),
            store,
            origin: origin.into(),
            path: None,
        }
    }

    /// The projection running npm under `path` as its `PATH`, in place of
    /// the process's own.
    pub fn with_path(self, path: impl Into<OsString>) -> NpmProjection {
        NpmProjection {
            path: Some(path.into()),
            ..self
        }
    }

    /// The projection seam and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Projection, ECOSYSTEM)
    }
}

impl Projection for NpmProjection {
    /// `output` packed at the component's version by npm's own packager,
    /// its bytes the tarball npm wrote and its name the package's own;
    /// npm promises no same bytes across its versions, so it answers it
    /// cannot promise them. With no version, absent naming cache
    /// entries: npm packs none.
    fn pack(
        &self,
        output: &Output,
        _: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        let Some(at) = version else {
            return Err(no_cache_entries(&NpmProjection::source()));
        };
        pack::pack(self.path.as_deref(), output, at.version)
    }

    /// A registry read layout at `at` of exactly the artifacts given,
    /// each tarball read through the store and checked against its
    /// layer's digest, and one packument per name listing the versions
    /// given; absent naming cache entries for cache entries, which npm
    /// packs none of (a-layout-holds-only-versions-its-policy-satisfies,
    /// an-address-a-client-records-names-no-host-and-no-owner).
    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        match contents {
            Contents::Artifacts(artifacts) => layout::render(self.store.as_ref(), artifacts, at),
            Contents::CacheEntries(_) => Err(no_cache_entries(&NpmProjection::source())),
        }
    }

    /// `request`, one of npm's own, answered from the layout in npm's
    /// registry protocol: a packument by its name, from the layout alone,
    /// its tarballs' addresses made absolute under the request's base, and
    /// a tarball by the path its packument names, one the layout lacks
    /// asked of the core once through `miss`
    /// (sync-renders-each-ecosystems-own-layout-under-the-policy,
    /// a-layout-holds-only-versions-its-policy-satisfies). Every answer
    /// npm reads is a response, a refusal, an absence or an unreadable
    /// answer one whose `error` carries its words.
    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response> {
        serve::serve(layout, request, miss)
    }

    /// Every package the checkout's `npm-shrinkwrap.json`, else its
    /// `package-lock.json`, pins, as it spells them, then each range its
    /// root `package.json` and its workspaces' declare for a family name,
    /// of a scope its `.npmrc` sends to the host's serving process, that
    /// the lockfile pins at no version, as the manifest spells it, each
    /// name and range once; absent naming the lockfile where it holds no
    /// lockfile and no family range
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>> {
        let checkout = Path::new(checkout);
        let pinned = match lockfile::find(checkout) {
            Some(path) => Some(lockfile::pins(&path)?),
            None => None,
        };
        let scopes = family::scopes(checkout, &self.origin)?;
        let declared = declared::declared(checkout, &scopes)?;
        let held: BTreeSet<&EcosystemName> = pinned.iter().flatten().map(|p| &p.name).collect();
        let ranges: Vec<Requirement> = declared
            .into_iter()
            .filter(|r| !held.contains(&r.name))
            .collect();
        if pinned.is_none() && ranges.is_empty() {
            return Err(no_lockfile(&NpmProjection::source()));
        }
        let pins = pinned.into_iter().flatten().map(Pin::Version);
        Ok(pins.chain(ranges.into_iter().map(Pin::Range)).collect())
    }

    /// Each family package the `package.json` inside `held`'s tarball
    /// requires, with its range as written: the names of the scopes the
    /// bound checkout's `.npmrc` sends to the host's serving process, of
    /// its `dependencies`, `optionalDependencies` and the
    /// `peerDependencies` npm installs, a bundled name and a spec that is
    /// no range passed over
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    /// The tarball is read through the store by the digest `held` names
    /// and checked against it; one the store does not hold, or with no
    /// `package.json`, is unreadable naming the artifact.
    fn requires(&self, held: &Artifact) -> SeamResult<Vec<Requirement>> {
        let scopes = family::scopes(&self.root, &self.origin)?;
        let (_, bytes) = tarball::read(self.store.as_ref(), held)?;
        let manifest = tarball::package_json(held, &bytes)?;
        let manifest: family::Manifest = serde_json::from_slice(&manifest).map_err(|e| {
            SeamError::unreadable(
                &NpmProjection::source(),
                format!(
                    "the package.json of {} {} at {}",
                    held.meta.name(),
                    held.meta.version(),
                    held.digest
                ),
                Some(e.to_string()),
            )
        })?;
        Ok(manifest.requires(&scopes))
    }

    /// Those of `versions` within `range` by npm's own rules, newest
    /// first by npm's own order of versions, a prerelease within a
    /// range only where npm takes it there; a version or a range that
    /// does not parse is within nothing
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    fn satisfying(&self, range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>> {
        let Ok(range) = nodejs_semver::Range::parse(range.as_str()) else {
            return Ok(Vec::new());
        };
        let mut within: Vec<(nodejs_semver::Version, &Version)> = versions
            .iter()
            .filter_map(|v| {
                nodejs_semver::Version::parse(v.as_str())
                    .ok()
                    .map(|p| (p, v))
            })
            .filter(|(parsed, _)| range.satisfies(parsed))
            .collect();
        within.sort_by(|(a, _), (b, _)| b.cmp(a));
        within.dedup_by(|(a, _), (b, _)| a == b);
        Ok(within.into_iter().map(|(_, v)| v.clone()).collect())
    }

    /// `pin` fetched from the npm registry at `upstream`: its packument,
    /// the version's tarball address and the sha512 of its integrity,
    /// then the tarball as the upstream serves it
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        fetch::fetch(upstream, pin)
    }
}
