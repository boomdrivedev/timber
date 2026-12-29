//! Consumer layouts: each version a checkout's lockfile pins, found in
//! the store by its ecosystem, name and version alone, judged under the
//! layout's policy, and rendered into the checkout when its claims satisfy
//! it (a-layout-holds-only-versions-its-policy-satisfies,
//! an-address-a-client-records-names-no-host-and-no-owner,
//! a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
//! an-artifacts-name-points-at-its-versions-index). A pin is resolved
//! through the name `artifact/<ecosystem>/<name>@<version>` to the
//! version's index, and the artifact of that ecosystem and name found in
//! the index by its metadata; the digests resolved are the ones acted on
//! (every-act-resolves-a-name-to-a-digest-first). A name the store does
//! not hold is absent, as most of a lockfile's pins are, and never a
//! refusal (absent-refused-and-unreadable-are-three-answers).
//!
//! A layout's policy is stacked
//! (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
//! The consuming repository's policy for layouts is read once at the
//! landed revision sync runs for, never from the checkout
//! (the-policy-is-read-from-a-landed-revision), and where its file writes
//! a layout line, that line judges every version. Where it writes none,
//! with a file whose layout policy is the given or with no policy file,
//! each version is judged under its publisher's, read from the one
//! layout-policy claim on the version's index that counts, each claim it
//! requires counted only through a signer the consumer reads it through
//! too; and where no such claim counts, under the given, a promotion by
//! the signers the consumer's file lets claim one, so a version is held
//! only once a counted move reached it
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! a-channel-move-is-signed-by-whoever-makes-it). A promotion counts
//! under any policy only as each apply counts its move, by the check's own
//! tests: a `ci` move by a key that is listed, or by a workflow in a run on
//! the layout's governed branch, the branch its sync runs for, with the
//! version's build record, and a `person` move signed by a member in no run
//! (a-given-layout-admits-what-a-counted-move-reached,
//! offering-is-never-trusting). Every version
//! thus has a policy, so no layout holds a version judged under none
//! (a-layout-holds-only-versions-its-policy-satisfies).
//!
//! A consumer reads each claim, the layout-policy claim among them,
//! through the signers its file names that may make it, since a
//! repository whose file names signers reads under its file alone; and
//! only for a claim its file names no signer for, or with no policy file,
//! through the host's trusted signers: its own signer and the signers its
//! bindings name, so a host consumes what it published itself
//! (the-host-binds-its-seams-in-one-file). A signer the file lets claim
//! provenance alone reads no promotion. A version is
//! held only when each claim the policy requires, in its order, is
//! satisfied by a claim attached to its index or its artifact that a
//! signer the policy names made and may make
//! (a-layout-holds-only-versions-its-policy-satisfies,
//! a-claim-counts-only-through-a-signer-the-policy-names); the first that
//! none satisfies is the refusal, naming it.
//!
//! The core closes a layout
//! (the-core-closes-a-layout-through-the-projection-and-the-store). Each
//! version the lockfile pins is judged; then each range the checkout's
//! manifest declares for a name no lockfile pins, and, level by level,
//! each range the versions held the level before require, each name and
//! range once. A range is met by a version of its name the layout holds
//! that the projection answers is within it; otherwise the store's listing
//! of the name is given to the projection, and the versions it answers
//! within the range, newest first, are judged as a pin is until one is
//! held. The projection answers which versions are within a range, their
//! order and what a version requires; the core reads no manifest and
//! orders no version (the-core-names-no-outside-system).
//!
//! A layout lives at `.timber/layouts/<ecosystem>/` under the
//! checkout's working tree, the same place on every host, and `.timber/`
//! ignores itself to git
//! (an-address-a-client-records-names-no-host-and-no-owner). Every read of
//! a layout comes before any write: the projection renders exactly the
//! versions held, so a version refused now leaves the layout
//! (a-layout-holds-only-versions-its-policy-satisfies), and a read its
//! source cannot answer, or a render that fails, leaves the layout as it
//! was, answered from the host's record of what it holds. The record is
//! one file per layout under the checkout's own git directory, rewritten
//! whole by each render
//! (every-record-is-readable-with-no-timber-process-running). One render
//! of a layout runs at a time: each holds the layout's lock beside its
//! record from its first read to the record's write, so the record always
//! names what the layout holds.
//!
//! A served layout's client may ask for a version the layout lacks: the
//! core resolves and judges that one version as a pin, under the policy
//! a sync in the checkout would use, and where the policy admits it,
//! renders the layout holding what its record holds and it, and records it
//! (a-layout-holds-only-versions-its-policy-satisfies). A version refused,
//! absent or unreadable leaves the layout and its record as they were.
//!
//! A pin the owner's names do not hold is read through the host's
//! pull-through cache, in one order for a sync and a miss alike
//! ([`found`]): the owner's name first, so a public package never shadows
//! an owner's of the same name; then its upstream name,
//! `upstream/<ecosystem>/<name>@<version>`, at the package another sync
//! kept; then, where the host binds an upstream for the ecosystem, a fetch
//! through the projection, its bytes checked against the upstream's
//! checksum before anything is kept, kept as one artifact, its `fetch`
//! claim signed by the host's own signer and attached, and its upstream
//! name made last, so no reader finds a kept package without its claim;
//! else absent as before. A fetch alone writes before its version is
//! judged, into the registry, since the claim it keeps is what the
//! judgment reads
//! (timber-reads-public-packages-through-a-pull-through-cache).

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    no_serving, upstream_name, Artifact, ArtifactMeta, AskedOf, Asker, Audience, Branch, BuildId,
    Check, Claim, ClaimKind, Contents, Digest, Ecosystem, EcosystemName, Envelope, FetchBody, Held,
    LandedResult, Layout, Manifest, Name, NamedSigner, Origin, Outcome, Pin, Pinned, Policy,
    Projection, Promotion, Request, Required, RequiredClaim, Requirement, Revision, Seam,
    SeamError, SeamResult, Seams, SignerId, Source, Store, UnknownKey, Upstream, Version, Why,
};

use crate::cache::{lacking_json, not_taken_json};
use crate::check::{self, channel_of, Signed};
use crate::names;
use crate::publisher::Publisher;
use crate::standing::stands;
use crate::{
    also, answer_json, layout_address, origin, policy_at, sync, AskedPolicy, Filled, History,
    Landed, Provenance, RepositoryName, SyncAsk, BOUND,
};
use crate::{result_by, tell, tell_run, Carried, Carrier, Recorded, Told};

/// The artifact space, spelled once in the seams and read back there
/// (an-artifacts-name-points-at-its-versions-index).
pub use timber_seams::{artifact_name, ARTIFACT};

/// A pin's own answer inside the answer of the reads it took. A read its
/// source answered unreadable or refused is the outer answer, and leaves
/// the layout as it was. Absent, refused under the policy, and
/// unreadable for what the core found in what the store held are the
/// pin's own, inner answer, and every other pin is judged and rendered
/// all the same.
pub type Pinning<T> = SeamResult<SeamResult<T>>;

/// A pin found: the index its name resolved to, the one artifact of the
/// pin's ecosystem, name and version the index names
/// (an-artifacts-name-points-at-its-versions-index), every artifact
/// the index names, in its order, whose build record a `ci` move counts
/// on (a-given-layout-admits-what-a-counted-move-reached), and the
/// revision the index names, none where it names none, which a move's
/// claim names too (every-claim-names-its-revision-and-its-build).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Located {
    pub index: Digest,
    pub artifact: Artifact,
    pub artifacts: Vec<Artifact>,
    pub revision: Option<Revision>,
}

/// `pin` of `ecosystem` resolved to its index and the artifact in it
/// (every-act-resolves-a-name-to-a-digest-first,
/// an-artifacts-name-points-at-its-versions-index). A name the store does
/// not hold is absent naming the name; a name at a digest holding no
/// index, or at an index naming no one artifact of that ecosystem, name
/// and version, is unreadable naming the name and the digest. A resolve
/// or read its source answers unreadable or refused is the outer answer.
pub fn locate(store: &dyn Store, ecosystem: &Ecosystem, pin: &Pinned) -> Pinning<Located> {
    let name = artifact_name(ecosystem, &pin.name, &pin.version);
    let index = match store.resolve(&name) {
        Ok(index) => index,
        Err(SeamError::Absent(a)) => {
            return Ok(Err(SeamError::absent(&a.source, format!("name {name}"))))
        }
        Err(not) => return Err(not),
    };
    let not_found = |said: String| {
        SeamError::unreadable(
            &Source::new(Seam::Store, BOUND),
            format!("{name} at {index}"),
            Some(said),
        )
    };
    let meta = match store.read(&index) {
        Ok(Held::Manifest(Manifest::Index(meta))) => meta,
        Ok(_) => return Ok(Err(not_found(format!("{index} holds no index")))),
        Err(SeamError::Absent(_)) => return Ok(Err(not_found(format!("{index} is not held")))),
        Err(not) => return Err(not),
    };
    let named: Vec<&Artifact> = meta
        .artifacts()
        .iter()
        .filter(|a| {
            a.meta.ecosystem() == ecosystem
                && a.meta.name() == &pin.name
                && a.meta.version() == &pin.version
        })
        .collect();
    match named.as_slice() {
        [artifact] => Ok(Ok(Located {
            index,
            artifact: (*artifact).clone(),
            artifacts: meta.artifacts().to_vec(),
            revision: meta.revision().cloned(),
        })),
        none_or_several => Ok(Err(not_found(format!(
            "{index} names {} artifacts of {ecosystem} {} {}, and a pin takes one",
            none_or_several.len(),
            pin.name,
            pin.version
        )))),
    }
}

/// A public package read through the pull-through cache: the upstream
/// name it was read through, the kept artifact the name is at, and the
/// upstream it was fetched from on this read, none where the registry held
/// it already, kept by an earlier sync, another host or a fetch that won a
/// race (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Public {
    pub name: Name,
    pub artifact: Artifact,
    pub fetched: Option<Upstream>,
}

/// Where a pin was read: the owner's package, through its index, or a
/// public package, through its upstream name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinRead {
    Owner(Located),
    Public(Public),
}

/// `pin` of `ask`'s ecosystem read through the core's one resolution, a
/// sync's and a miss's alike
/// (timber-reads-public-packages-through-a-pull-through-cache): the
/// owner's name, `artifact/<ecosystem>/<name>@<version>`, located as
/// [`locate`] locates it, the upstream asked nothing; else the upstream
/// name, the kept artifact it is at, whether or not the host binds an
/// upstream; else, where `ask` binds an upstream for the ecosystem, the
/// version fetched from it ([`fetched`]); else the owner's name's absence,
/// naming it, as before.
pub fn found(seams: &Seams, ask: &RenderAsk, pin: &Pinned) -> Pinning<PinRead> {
    let store = seams.store.as_ref();
    let absent = match locate(store, &ask.ecosystem, pin)? {
        Ok(located) => return Ok(Ok(PinRead::Owner(located))),
        Err(absent @ SeamError::Absent(_)) => absent,
        Err(not) => return Ok(Err(not)),
    };
    let name = upstream_name(&ask.ecosystem, &pin.name, &pin.version);
    match kept_package(store, &ask.ecosystem, pin, &name)? {
        Some(Ok(public)) => return Ok(Ok(PinRead::Public(public))),
        Some(Err(not)) => return Ok(Err(not)),
        None => {}
    }
    let Some(upstream) = ask.upstreams.get(&ask.ecosystem) else {
        return Ok(Err(absent));
    };
    Ok(fetched(seams, ask, pin, &name, upstream)?.map(PinRead::Public))
}

/// The package kept under `name`, `pin`'s upstream name: none where the
/// store holds no such name; the kept artifact where the name's digest
/// holds an artifact of `ecosystem`, `pin`'s name and its version, and
/// unreadable naming the name and the digest where it holds anything
/// else, an index among it. A resolve or read its source answers
/// unreadable or refused is the outer answer.
fn kept_package(
    store: &dyn Store,
    ecosystem: &Ecosystem,
    pin: &Pinned,
    name: &Name,
) -> SeamResult<Option<SeamResult<Public>>> {
    let at = match store.resolve(name) {
        Ok(at) => at,
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    let not_kept = |said: String| {
        SeamError::unreadable(
            &Source::new(Seam::Store, BOUND),
            format!("{name} at {at}"),
            Some(said),
        )
    };
    let meta = match store.read(&at) {
        Ok(Held::Manifest(Manifest::Artifact { meta, .. })) => meta,
        Ok(Held::Manifest(Manifest::Index(_))) => {
            return Ok(Some(Err(not_kept(format!(
                "{at} holds an index, and a kept package is one artifact"
            )))))
        }
        Ok(Held::Bytes(_)) => return Ok(Some(Err(not_kept(format!("{at} holds no artifact"))))),
        Err(SeamError::Absent(_)) => return Ok(Some(Err(not_kept(format!("{at} is not held"))))),
        Err(not) => return Err(not),
    };
    if meta.ecosystem() != ecosystem || meta.name() != &pin.name || meta.version() != &pin.version {
        return Ok(Some(Err(not_kept(format!(
            "{at} holds {} {} {}, not {ecosystem} {} {}",
            meta.ecosystem(),
            meta.name(),
            meta.version(),
            pin.name,
            pin.version
        )))));
    }
    Ok(Some(Ok(Public {
        name: name.clone(),
        artifact: Artifact { digest: at, meta },
        fetched: None,
    })))
}

/// `pin` fetched once from `upstream` through `ask`'s projection, by its
/// name and its version alone, and kept under `name`, its upstream name
/// (timber-reads-public-packages-through-a-pull-through-cache): with no
/// signer to sign the fetch, the host's file naming no `[signing]`,
/// unreadable naming `[signing]`, the upstream asked nothing; a version
/// the upstream lacks, the projection's absence; an upstream that cannot
/// be read, the outer answer, nothing kept. Fetched, the bytes are
/// checked against the upstream's checksum before anything is written,
/// bytes of another checksum unreadable naming the upstream, the package
/// and both checksums; then put, their artifact put, the `fetch` claim
/// signed by the host's signer and attached, and the name made from
/// nothing at the artifact last, so no reader finds a kept package
/// without its claim. A write the store, or a signature the signer, does
/// not make is the pin's answer, with its words, and no name is made. A
/// make refused because the name is at another artifact is a race another
/// fetch won: that package is read and answered, and this one left
/// unnamed.
fn fetched(
    seams: &Seams,
    ask: &RenderAsk,
    pin: &Pinned,
    name: &Name,
    upstream: &Upstream,
) -> Pinning<Public> {
    let what = format!("the fetch of {} {} from {upstream}", pin.name, pin.version);
    let Some(fetcher) = &ask.fetcher else {
        return Ok(Err(SeamError::unreadable(
            &Source::new(Seam::Host, BOUND),
            what,
            Some(
                "the host's file names no [signing], and a kept package carries the claim of \
                 the host that fetched it: name the host's signer under [signing]"
                    .into(),
            ),
        )));
    };
    let projection = seams.projection(&ask.ecosystem).ok_or_else(|| {
        SeamError::absent(
            &Source::new(Seam::Host, BOUND),
            format!("projection for {}", ask.ecosystem),
        )
    })?;
    let got = match projection.fetch(upstream, pin) {
        Ok(got) => got,
        Err(absent @ SeamError::Absent(_)) => return Ok(Err(absent)),
        Err(not) => return Err(not),
    };
    let wrong = |said: String| {
        Ok(Err(SeamError::unreadable(
            &Source::new(Seam::Projection, BOUND),
            what.clone(),
            Some(said),
        )))
    };
    if got.meta.ecosystem() != &ask.ecosystem
        || got.meta.name() != &pin.name
        || got.meta.version() != &pin.version
    {
        return wrong(format!(
            "the upstream answered {} {} {}",
            got.meta.ecosystem(),
            got.meta.name(),
            got.meta.version()
        ));
    }
    if !got.checksum.matches(&got.bytes) {
        return wrong(format!(
            "the upstream gives the checksum {} for {} {}, and the bytes read from {} are {}",
            got.checksum,
            pin.name,
            pin.version,
            got.address,
            got.checksum.of_same_kind(&got.bytes)
        ));
    }
    let store = seams.store.as_ref();
    let bytes = match store.put_bytes(&got.bytes) {
        Ok(put) => put.digest,
        Err(not) => return Ok(Err(not)),
    };
    let artifact = match store.put_artifact(&Manifest::Artifact {
        meta: got.meta.clone(),
        layers: vec![bytes],
    }) {
        Ok(put) => put.digest,
        Err(not) => return Ok(Err(not)),
    };
    let claim = FetchBody {
        ecosystem: ask.ecosystem.clone(),
        name: pin.name.clone(),
        version: pin.version.clone(),
        upstream: upstream.clone(),
        address: got.address.clone(),
        checksum: got.checksum.clone(),
        fetched_at: ask.when,
    }
    .claim(artifact.clone());
    // It names no repository: every repository of the registry reads the one
    // kept package, and naming the checkout that asked first would tell the
    // others who uses what
    // (each-claim-that-timber-signs-names-its-repository-and-its-component).
    let envelope = match names::sign(seams, claim, &Origin::NONE, None, fetcher) {
        Ok(envelope) => envelope,
        Err(not) => return Ok(Err(not)),
    };
    if let Err(not) = store.attach(&artifact, &envelope) {
        return Ok(Err(not));
    }
    match store.name(name, &artifact, None) {
        Ok(()) => Ok(Ok(Public {
            name: name.clone(),
            artifact: Artifact {
                digest: artifact,
                meta: got.meta,
            },
            fetched: Some(upstream.clone()),
        })),
        Err(SeamError::Refused(r)) if matches!(r.why, Why::NameAt { at: Some(_) }) => {
            match kept_package(store, &ask.ecosystem, pin, name)? {
                Some(read) => Ok(read),
                None => Ok(Err(SeamError::Refused(r))),
            }
        }
        Err(not) => Ok(Err(not)),
    }
}

/// The consuming repository's own policy for layouts: the landed revision
/// it was read at, the claims it requires in its order, whether it is the
/// given its file answers where it writes no layout line, which lies
/// beneath the publisher's, or a line it writes, which judges every
/// version; and the signers its file names, each with what it may claim,
/// through whom alone it reads a claim its file names one for
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    pub revision: Revision,
    pub claims: Vec<RequiredClaim>,
    pub given: bool,
    pub signers: Vec<NamedSigner>,
}

/// Which policy judged a version, as the answer and the record name it:
/// the consumer's own layout line at the landed revision, its
/// publisher's at the revision the publisher's claim names, or the
/// given, at the consumer's landed revision where its file gave it and
/// at none where it has no policy file
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim);
/// and for a public package read through the pull-through cache, the
/// consumer's `[upstream]` line at the landed revision, or the given for
/// upstream packages, at the landed revision where its file gave it and
/// at none where it has no policy file
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyOf {
    Own { revision: Revision },
    Publisher { revision: Revision },
    Given { revision: Option<Revision> },
    UpstreamOwn { revision: Revision },
    UpstreamGiven { revision: Option<Revision> },
}

impl PolicyOf {
    /// Whether this is the policy for upstream packages, under which a
    /// public package alone is judged.
    pub fn is_upstream(&self) -> bool {
        matches!(
            self,
            PolicyOf::UpstreamOwn { .. } | PolicyOf::UpstreamGiven { .. }
        )
    }
}

/// The consuming repository's policy for layouts at `landed`, its
/// written layout line or its file's given, marked so, never the
/// checkout's (the-policy-is-read-from-a-landed-revision); none where
/// the policy answers absent, a repository with no policy file; the
/// policy's own answer where it cannot say
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
pub fn own_policy(policy: &dyn Policy, landed: &Landed) -> SeamResult<Option<Own>> {
    match policy_at(policy, landed, &Audience::Layout) {
        Ok(Required::Layout {
            claims,
            given,
            signers,
        }) => Ok(Some(Own {
            revision: landed.revision().clone(),
            claims,
            given,
            signers,
        })),
        Ok(required) => Ok(Some(Own {
            revision: landed.revision().clone(),
            claims: required.claims().to_vec(),
            given: false,
            signers: Vec::new(),
        })),
        Err(SeamError::Absent(_)) => Ok(None),
        Err(not) => Err(not),
    }
}

/// The consuming repository's policy for upstream packages at `landed`,
/// its `[upstream]` line or its file's given, marked so, in [`Own`]'s
/// form; none where the policy answers absent, a repository with no policy
/// file; the policy's own answer where it cannot say
/// (timber-reads-public-packages-through-a-pull-through-cache).
pub fn upstream_policy(policy: &dyn Policy, landed: &Landed) -> SeamResult<Option<Own>> {
    match policy_at(policy, landed, &Audience::Upstream) {
        Ok(Required::Upstream {
            claims,
            given,
            signers,
        }) => Ok(Some(Own {
            revision: landed.revision().clone(),
            claims,
            given,
            signers,
        })),
        Ok(required) => Ok(Some(Own {
            revision: landed.revision().clone(),
            claims: required.claims().to_vec(),
            given: false,
            signers: Vec::new(),
        })),
        Err(SeamError::Absent(_)) => Ok(None),
        Err(not) => Err(not),
    }
}

/// The consumer's policy for upstream packages as a sync, or a render on
/// a miss, judges under it: read at its landed revision the first time a
/// public package is judged, and once for every layout that shares it,
/// so a sync that reads no public package asks the policy nothing more
/// (timber-reads-public-packages-through-a-pull-through-cache); or as
/// already read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicPolicy {
    landed: Option<Landed>,
    older: bool,
    read: Arc<OnceLock<SeamResult<Option<Own>>>>,
}

impl PublicPolicy {
    /// The policy read at `landed`, as `asked` reads it, when a public
    /// package is first judged.
    pub fn at(landed: &Landed, asked: &AskedPolicy<'_>) -> PublicPolicy {
        PublicPolicy {
            landed: Some(landed.clone()),
            older: asked.is_older(),
            read: Arc::new(OnceLock::new()),
        }
    }

    /// The policy as read already: `own`, or none for a consumer with no
    /// policy file.
    pub fn read(own: Option<Own>) -> PublicPolicy {
        PublicPolicy {
            landed: None,
            older: false,
            read: Arc::new(OnceLock::from(Ok(own))),
        }
    }

    /// The policy, read through `policy` where it was not read yet.
    fn get(&self, policy: &dyn Policy) -> SeamResult<Option<Own>> {
        self.read
            .get_or_init(|| match &self.landed {
                Some(landed) if self.older => upstream_policy(policy.older().as_ref(), landed),
                Some(landed) => upstream_policy(policy, landed),
                None => Ok(None),
            })
            .clone()
    }
}

/// The body of the publisher's layout-policy claim: the claims a layout
/// must require, in the policy's order
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
pub fn layout_policy_body(claims: &[RequiredClaim]) -> Value {
    json!({ "claims": claims })
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
struct LayoutPolicyBody {
    claims: Vec<RequiredClaim>,
}

/// The claims that the layout policy `claim` requires, whatever form it is
/// in and passing over a member that timber does not know; none for a
/// claim of another kind, and one whose body is no layout policy's.
pub(crate) fn layout_policy_claims(claim: &Claim) -> Option<Vec<RequiredClaim>> {
    if claim.kind != ClaimKind::LayoutPolicy {
        return None;
    }
    let body: LayoutPolicyBody = serde_json::from_value(claim.body.clone()).ok()?;
    Some(body.claims)
}

/// Whether two layout policies require the same claims, two that cannot be
/// read being the same only where their bodies are.
fn same_layout_policy(a: &Claim, b: &Claim) -> bool {
    match (layout_policy_claims(a), layout_policy_claims(b)) {
        (Some(a), Some(b)) => a == b,
        _ => a.body == b.body,
    }
}

/// The signers a consumer reads a claim of `kind`, for `check` where it
/// is a verdict, through: those `own`'s file names that may make it,
/// where it names one, since a repository whose file names signers reads
/// under its file alone; otherwise `trusted`, the host's own signer and
/// the signers its bindings name, each allowed that claim alone, as for
/// a consumer with no policy file
/// (the-host-binds-its-seams-in-one-file).
pub fn readers(
    own: Option<&Own>,
    trusted: &[NamedSigner],
    kind: ClaimKind,
    check: Option<&Check>,
) -> Vec<NamedSigner> {
    let may = |s: &&NamedSigner| {
        s.kinds.contains(&kind)
            && (kind != ClaimKind::Verdict || check.is_some_and(|c| s.checks.contains(c)))
    };
    let named: Vec<NamedSigner> = own
        .map_or(&[][..], |own| own.signers.as_slice())
        .iter()
        .filter(may)
        .cloned()
        .collect();
    if !named.is_empty() {
        return named;
    }
    trusted
        .iter()
        .map(|t| NamedSigner {
            kinds: vec![kind],
            checks: check.into_iter().cloned().collect(),
            ..t.clone()
        })
        .collect()
}

/// `claims`, of the consumer's own file, each naming no signer read
/// through the signers the consumer reads its claim through
/// ([`readers`]); each naming signers kept as its file names them.
fn read_through(
    own: Option<&Own>,
    trusted: &[NamedSigner],
    claims: Vec<RequiredClaim>,
) -> Vec<RequiredClaim> {
    claims
        .into_iter()
        .map(|claim| {
            if !claim.signers.is_empty() {
                return claim;
            }
            RequiredClaim {
                signers: readers(own, trusted, claim.kind, claim.check.as_ref()),
                ..claim
            }
        })
        .collect()
}

/// `claims`, a publisher's policy, each narrowed to the signers it names
/// that the consumer reads its claim through ([`readers`]), each
/// verified by the key the consumer reads it by and allowed what the
/// publisher's policy lets it claim; a claim naming no signer read
/// through the consumer's
/// (a-claim-counts-only-through-a-signer-the-policy-names). A claim none
/// of whose signers the consumer reads it through names none, and so is
/// found wanting.
fn narrowed(
    own: Option<&Own>,
    trusted: &[NamedSigner],
    claims: Vec<RequiredClaim>,
) -> Vec<RequiredClaim> {
    claims
        .into_iter()
        .map(|claim| {
            let readers = readers(own, trusted, claim.kind, claim.check.as_ref());
            if claim.signers.is_empty() {
                return RequiredClaim {
                    signers: readers,
                    ..claim
                };
            }
            RequiredClaim {
                signers: claim
                    .signers
                    .into_iter()
                    .filter_map(|named| {
                        let reader = readers.iter().find(|r| r.id == named.id)?;
                        Some(NamedSigner {
                            verified_by: reader.verified_by.clone(),
                            ..named
                        })
                    })
                    .collect(),
                ..claim
            }
        })
        .collect()
}

/// The given policy for a layout and its claims: a promotion by the
/// signers the consumer's file, `own`, lets claim one, as its file gives
/// it (a-claim-counts-only-through-a-signer-the-policy-names); where the
/// file names no signer that may claim a promotion, or with no policy
/// file, read through the host's trusted signers ([`read_through`]), so a
/// version is held once a counted move reached it
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// a-channel-move-is-signed-by-whoever-makes-it).
fn given(own: Option<&Own>, trusted: &[NamedSigner]) -> (PolicyOf, Vec<RequiredClaim>) {
    let (revision, claims) = match own {
        Some(own) => (Some(own.revision.clone()), own.claims.clone()),
        None => (
            None,
            vec![RequiredClaim {
                kind: ClaimKind::Promotion,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: Vec::new(),
                asked_of: AskedOf::Every,
            }],
        ),
    };
    (
        PolicyOf::Given { revision },
        read_through(own, trusted, claims),
    )
}

/// The policy `version`, whose index is `index`, is judged under, and the
/// claims it requires, as a stack: the consumer's `own` layout line where
/// its file writes one; otherwise its publisher's, the one layout-policy
/// claim about the index among `on_index`, the index's attestations, that
/// verify's telling says a signer the consumer reads a layout-policy
/// claim through made, its claims each counted only through a signer the
/// consumer reads it through too ([`readers`]: its file's signers for it,
/// else `trusted`, the host's); and where none counts, the given beneath
/// both
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
/// a-layout-holds-only-versions-its-policy-satisfies). A layout-policy
/// claim by any other signer stays attached and does not count
/// (a-claim-counts-only-through-a-signer-the-policy-names). Two of
/// different content are unreadable naming both, and neither is chosen,
/// as a fork is never chosen between
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head). A
/// signer that cannot say is the outer answer.
pub fn policy_for(
    seams: &Seams,
    own: Option<&Own>,
    trusted: &[NamedSigner],
    index: &Digest,
    on_index: &[Envelope],
    publisher: &Publisher<'_>,
) -> Pinning<(PolicyOf, Vec<RequiredClaim>)> {
    if let Some(written) = own.filter(|own| !own.given) {
        let policy = PolicyOf::Own {
            revision: written.revision.clone(),
        };
        let claims = read_through(own, trusted, written.claims.clone());
        return Ok(Ok((policy, claims)));
    }
    let counted_by = readers(own, trusted, ClaimKind::LayoutPolicy, None);
    let mut found: Vec<(Digest, Claim)> = Vec::new();
    for envelope in on_index {
        let Some(claim) = Claim::on(envelope, index) else {
            continue;
        };
        if claim.kind != ClaimKind::LayoutPolicy || claim.subject != *index {
            continue;
        }
        let told = tell(
            &seams.signers,
            &counted_by,
            index,
            envelope,
            Some(claim.kind),
        )?;
        // One of another repository or component is no policy of this version
        // (each-claim-that-timber-signs-names-its-repository-and-its-component).
        publisher.next();
        let told = names::hold(told, envelope, &publisher.read_for()?)?;
        if !told.counts {
            continue;
        }
        publisher.counted();
        if !found
            .iter()
            .any(|(_, held)| same_layout_policy(held, &claim))
        {
            found.push((envelope.digest(), claim));
        }
    }
    let store = Source::new(Seam::Store, BOUND);
    match found.as_slice() {
        [] => Ok(Ok(given(own, trusted))),
        [(envelope, claim)] => {
            let body: LayoutPolicyBody = match serde_json::from_value(claim.body.clone()) {
                Ok(body) => body,
                Err(e) => {
                    return Ok(Err(SeamError::unreadable(
                        &store,
                        format!("the layout policy {envelope} on {index}"),
                        Some(e.to_string()),
                    )))
                }
            };
            let policy = PolicyOf::Publisher {
                revision: claim.revision.clone(),
            };
            Ok(Ok((policy, narrowed(own, trusted, body.claims))))
        }
        several => {
            let claims: Vec<String> = several.iter().map(|(d, _)| d.to_string()).collect();
            Ok(Err(SeamError::unreadable(
                &store,
                format!("the layout policies {} on {index}", claims.join(" and ")),
                Some(format!(
                    "{} layout-policy claims of different content on one index, and none is chosen",
                    several.len()
                )),
            )))
        }
    }
}

/// Whether `told` satisfies `wanted`: it counts, by a signer the claim
/// names and may make it
/// (a-claim-counts-only-through-a-signer-the-policy-names), and is of
/// the claim's kind and, for a verdict, its check.
fn satisfies(told: &Told, wanted: &RequiredClaim) -> bool {
    told.counts
        && told.kind == Some(wanted.kind)
        && (wanted.kind != ClaimKind::Verdict || told.check == wanted.check)
}

/// Whether the version at `located` satisfies `required`, the claims its
/// policy requires, by `on_index` and `on_artifact`, the attestations
/// attached to its index and its artifact
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// a-claim-counts-only-through-a-signer-the-policy-names). Each required
/// claim, in the policy's order, is satisfied by an attestation, or a
/// verdict carried in a provenance among them, that verify's telling
/// says a signer the claim names made and may make. A verdict is one that
/// passed, by its own signed statement, in a provenance of the artifact's
/// that one of `publishers`, the signers a provenance is read through, made
/// ([`Carrier`]).
///
/// A claim of the promotion's kind counts only as each apply counts its
/// move (a-given-layout-admits-what-a-counted-move-reached): its body is a
/// promotion's about the version's index naming its asker's kind
/// ([`check::kind`]), read before it is told, so the signer seam is asked
/// nothing of one that names none (offering-is-never-trusting); then,
/// told as made by a signer the required claim names, the check's own
/// tests of its member ([`check::member`]), its run on `branch`, the
/// layout's governed branch, or, for a key's, the landing there
/// ([`check::ran`], [`LandingRead`]), and, where the index names
/// its revision, that the promotion's claim names the same one
/// ([`check::names_revision`]); for a person's move, how it stands in the
/// ledger that the member's root pins, by its place where the drive's store
/// holds it and else by its key at the ledger's last head, one that waits
/// counted, since a sync moves no channel
/// ([`Stands::counts`](crate::standing::Stands::counts)); and for a `ci` move the
/// version's build record ([`check::build_record`]) through the same
/// signers, at the revision the promotion's claim names, over the claims
/// of each artifact of the index, read from the store only then, so a
/// version admitted by a person's move reads nothing more. A promotion no
/// named signer made counts for nothing and goes unnamed.
///
/// The first required claim that none satisfies is refused
/// [`Why::VersionWanting`], naming it and the signers checked, its words
/// naming each promotion that counted for nothing for its kind, its
/// member, its run, its key, its revision or its build record, in the words
/// the check of a move refuses it with. A claim by an expired signer counts,
/// and the answer names the expired signers whose claims counted
/// (a-lapsed-signers-signature-is-made-and-expired). Each claim counts only
/// as one of `publisher`, the version's own repository and component
/// (each-claim-that-timber-signs-names-its-repository-and-its-component). A signer or a ledger
/// that cannot say, or a store that cannot answer, is the outer answer; a
/// claim list the store does not hold is the pin's own, unreadable naming
/// its digest.
pub fn judge(
    seams: &Seams,
    (branch, policy_at): (&Branch, Option<&Revision>),
    (required, publishers): (&[RequiredClaim], &[NamedSigner]),
    located: &Located,
    on_index: &[Envelope],
    on_artifact: &[Envelope],
    publisher: &Publisher<'_>,
) -> Pinning<Vec<SignerId>> {
    let attached = [
        (&located.index, on_index),
        (&located.artifact.digest, on_artifact),
    ];
    let mut expired: Vec<SignerId> = Vec::new();
    let mut built: Option<Vec<(Digest, Vec<Envelope>)>> = None;
    for wanted in required {
        let mut counted: Option<Told> = None;
        let mut vouched: Vec<SignerId> = Vec::new();
        let mut uncounted: Vec<String> = Vec::new();
        'attached: for (on, envelopes) in attached {
            for envelope in envelopes {
                publisher.next();
                let claim = Claim::from_envelope(envelope);
                let kind = claim.as_ref().map(|c| c.kind);
                if kind == Some(ClaimKind::Promotion) && wanted.kind == ClaimKind::Promotion {
                    let Some((claim, promotion)) = claim
                        .as_ref()
                        .and_then(|c| Promotion::of(c).map(|p| (c, p)))
                        .filter(|(_, p)| p.to.index == located.index)
                    else {
                        continue;
                    };
                    let asker = promotion.asker;
                    let (told, made) =
                        tell_run(&seams.signers, &wanted.signers, on, envelope, kind)?;
                    let told = names::hold(told, envelope, &publisher.read_for()?)?;
                    uncounted.extend(told.is_misnamed().map(|not| not.to_string()));
                    let (true, Some(made)) = (satisfies(&told, wanted), made) else {
                        continue;
                    };
                    let mut landing = LandingRead {
                        seams,
                        branch,
                        revision: &claim.revision,
                        results: None,
                    };
                    let moved = landing.judged(|results| {
                        let governed = (branch, check::Reads::of(results));
                        check::member(&channel_of(&promotion), asker, &made)?;
                        check::ran(&seams.signers, &wanted.signers, governed, asker, &made)?;
                        match &located.revision {
                            Some(revision) => check::names_revision(&claim.revision, revision),
                            None => Ok(()),
                        }
                    })?;
                    if let Err(words) = moved {
                        uncounted.push(words);
                        continue;
                    }
                    let signed = Signed {
                        asker,
                        made,
                        stands: None,
                    };
                    match check::by_a_standing_key(
                        seams,
                        policy_at,
                        &wanted.signers,
                        envelope,
                        &signed,
                        check::MadeAt::Earlier,
                    ) {
                        Ok(()) => {}
                        Err(not @ SeamError::Refused(_)) => {
                            uncounted.push(words(not));
                            continue;
                        }
                        Err(not) => return Err(not),
                    }
                    let made = signed.made;
                    if asker == Asker::Person {
                        let stands = stands(seams, &wanted.signers, &made, &envelope.digest())?;
                        if let Err(not) = stands.counts() {
                            uncounted.push(words(not));
                            continue;
                        }
                    }
                    if asker == Asker::Ci {
                        if built.is_none() {
                            built = match index_claims(seams.store.as_ref(), located, on_artifact)?
                            {
                                Ok(read) => Some(read),
                                Err(not) => return Ok(Err(not)),
                            };
                        }
                        let artifacts: Vec<(&Digest, &[Envelope])> = built
                            .as_deref()
                            .unwrap_or_default()
                            .iter()
                            .map(|(artifact, own)| (artifact, own.as_slice()))
                            .collect();
                        let built = landing.judged(|results| {
                            let landed = check::Landing {
                                branch,
                                revision: &claim.revision,
                                results,
                                vouched: &[],
                                counted: &[],
                            };
                            check::build_record(
                                &seams.signers,
                                &publisher.read_for()?,
                                &landed,
                                &wanted.signers,
                                &artifacts,
                            )
                        })?;
                        if let Err(words) = built {
                            uncounted.push(words);
                            continue;
                        }
                    }
                    counted = Some(told);
                    break 'attached;
                }
                // A verdict counts only carried with its check, as verify
                // tells it.
                if kind == Some(wanted.kind) && wanted.kind != ClaimKind::Verdict {
                    let told = tell(&seams.signers, &wanted.signers, on, envelope, kind)?;
                    let told = names::hold(told, envelope, &publisher.read_for()?)?;
                    uncounted.extend(told.is_misnamed().map(|not| not.to_string()));
                    if satisfies(&told, wanted) {
                        counted = Some(told);
                        break 'attached;
                    }
                }
                if wanted.kind != ClaimKind::Verdict {
                    continue;
                }
                let Some(provenance) = claim.as_ref().and_then(Provenance::of) else {
                    continue;
                };
                let of_it: Vec<&Carried> = provenance
                    .carried
                    .iter()
                    .filter(|carried| wanted.check.as_ref() == Some(&carried.check))
                    .filter(|carried| carried.outcome == Outcome::Pass)
                    .collect();
                let Some(claim) = claim.as_ref().filter(|_| !of_it.is_empty()) else {
                    continue;
                };
                let carrier = Carrier::told(
                    &seams.signers,
                    Some(publishers).filter(|listed| !listed.is_empty()),
                    (on, located.revision.as_ref()),
                    (envelope, claim),
                    &publisher.read_for()?,
                )?;
                uncounted.extend(carrier.misnamed.as_ref().map(ToString::to_string));
                for carried in of_it {
                    if !carrier.vouches(carried) {
                        continue;
                    }
                    let told = Told {
                        on: on.clone(),
                        carried_in: Some(envelope.digest()),
                        ..result_by(
                            &seams.signers,
                            &wanted.signers,
                            publisher.read_for()?.repository,
                            Recorded::from(carried),
                        )?
                    };
                    uncounted.extend(told.is_misnamed().map(|not| not.to_string()));
                    if satisfies(&told, wanted) {
                        let lapsed = carrier.expired.iter();
                        vouched = lapsed.cloned().collect();
                        counted = Some(told);
                        break 'attached;
                    }
                }
            }
        }
        match counted {
            Some(told) => {
                publisher.counted();
                for signer in told
                    .made_by
                    .filter(|_| told.expired)
                    .into_iter()
                    .chain(vouched)
                {
                    if !expired.contains(&signer) {
                        expired.push(signer);
                    }
                }
            }
            None => {
                return Ok(Err(SeamError::refused(
                    &Source::new(Seam::Policy, BOUND),
                    Why::VersionWanting {
                        version: located.artifact.meta.clone(),
                        index: located.index.clone(),
                        wanting: wanted.clone(),
                        checked: wanted.signers.iter().map(|s| s.id.clone()).collect(),
                    },
                    (!uncounted.is_empty()).then(|| uncounted.join("; ")),
                )))
            }
        }
    }
    Ok(Ok(expired))
}

/// The landing of `revision`, the one that a promotion names, on `branch`, the
/// layout's governed branch, as a layout reads it: `results`, the signed
/// results that it names, none until it is read. A layout holds the history of
/// its own repository alone. A workflow's signature proves the branch of its
/// run, so a layout asks its landing only where what a key signed stands in
/// the way, since asking can be a fetch for each version
/// (a-layout-counts-a-move-on-the-branch-its-sync-runs-for).
struct LandingRead<'a> {
    seams: &'a Seams,
    branch: &'a Branch,
    revision: &'a Revision,
    results: Option<Vec<LandedResult>>,
}

impl LandingRead<'_> {
    /// What `test` answers with the landing as read so far, or, where it wants
    /// one that was not read ([`check::wants_the_landing`]), once it is read:
    /// a refusal in its words, with the landing's beside them where the branch
    /// has not landed the revision, as one of another repository. A landing
    /// that cannot be read is the outer answer, and no refusal
    /// (absent-refused-and-unreadable-are-three-answers).
    fn judged(
        &mut self,
        test: impl Fn(Option<&[LandedResult]>) -> SeamResult<()>,
    ) -> SeamResult<Result<(), String>> {
        let mut answer = test(self.results.as_deref());
        if self.results.is_none() && answer.as_ref().is_err_and(check::wants_the_landing) {
            match Landed::check(self.seams.landing.as_ref(), self.branch, self.revision) {
                Ok(landed) => {
                    self.results = landed.results(self.seams.landing.as_ref())?;
                    answer = test(self.results.as_deref());
                }
                Err(no @ SeamError::Unreadable(_)) => return Err(no),
                Err(no) => {
                    return Ok(answer.map_err(|not| format!("{}: {}", words(not), words(no))))
                }
            }
        }
        match answer {
            Ok(()) => Ok(Ok(())),
            Err(not @ SeamError::Refused(_)) => Ok(Err(words(not))),
            Err(not) => Err(not),
        }
    }
}

/// Why a promotion counted for nothing, in the words its refusal's
/// [`Why`] says it with, as the check of a move refuses it, or in those said
/// beside one that names nothing.
fn words(not: SeamError) -> String {
    match not {
        SeamError::Refused(r) => match (r.why, r.said) {
            (Why::Said, Some(said)) => said,
            (why, _) => why.to_string(),
        },
        other => other.to_string(),
    }
}

/// The claims of each artifact the index at `located` names, in its
/// order, which a `ci` move's build record is asked of: the pinned
/// artifact's, `on_artifact`, as read already, and each other's read from
/// `store`, a claim list it does not hold the pin's own answer,
/// unreadable naming its digest. The pinned artifact is asked whether or
/// not the list names it.
fn index_claims(
    store: &dyn Store,
    located: &Located,
    on_artifact: &[Envelope],
) -> Pinning<Vec<(Digest, Vec<Envelope>)>> {
    let pinned = &located.artifact.digest;
    let listed = located.artifacts.iter().any(|a| a.digest == *pinned);
    let mut read = Vec::new();
    for artifact in located
        .artifacts
        .iter()
        .chain((!listed).then_some(&located.artifact))
    {
        let own = if artifact.digest == *pinned {
            on_artifact.to_vec()
        } else {
            match claims_of(store, &artifact.digest)? {
                Ok(own) => own,
                Err(not) => return Ok(Err(not)),
            }
        };
        read.push((artifact.digest.clone(), own));
    }
    Ok(Ok(read))
}

/// The directory under a checkout's working tree that holds its layouts
/// and ignores itself to git
/// (an-address-a-client-records-names-no-host-and-no-owner).
pub const TIMBER_DIR: &str = ".timber";

/// Where the layout of `ecosystem` is rendered in the checkout whose
/// working tree is `tree`: `.timber/layouts/<ecosystem>` under it, a
/// place that names no host
/// (an-address-a-client-records-names-no-host-and-no-owner).
pub fn place(tree: &Path, ecosystem: &Ecosystem) -> PathBuf {
    tree.join(TIMBER_DIR)
        .join("layouts")
        .join(ecosystem.as_str())
}

/// The policy a layout was rendered under: the consumer's own layout line
/// at the landed revision, or, where it writes none, each version's
/// publisher's with the given beneath it, which each version's answer
/// names
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Under {
    Own { revision: Revision },
    Publisher,
}

impl Under {
    fn of(own: Option<&Own>) -> Under {
        match own.filter(|own| !own.given) {
            Some(own) => Under::Own {
                revision: own.revision.clone(),
            },
            None => Under::Publisher,
        }
    }
}

/// What render is asked: the layout's ecosystem; the pins and ranges its
/// projection read in the checkout; the layout's governed branch, the
/// branch that landed the revision its sync, or its render on a miss,
/// runs for, on which a `ci` move counts
/// (a-given-layout-admits-what-a-counted-move-reached); the consumer's own
/// policy for layouts, its layout line or its file's given, none where it
/// has no policy file;
/// the signers the host trusts, its own and those its bindings name,
/// through whom the consumer reads every claim its file names no signer for,
/// and every claim where it has no policy file
/// (the-host-binds-its-seams-in-one-file); the checkout's working tree;
/// when, in seconds since the Unix epoch by the asker's clock, since the core
/// reads none; and the upstream of each ecosystem the host's pull-through
/// cache fetches from, with the signer that signs a fetch's claim, none
/// where the host names no `[signing]`, and the consumer's policy for
/// upstream packages, which judges each public package alone
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderAsk {
    pub ecosystem: Ecosystem,
    pub pins: Vec<Pin>,
    pub branch: Branch,
    pub own: Option<Own>,
    pub trusted: Vec<NamedSigner>,
    pub tree: PathBuf,
    pub when: u64,
    pub upstreams: BTreeMap<Ecosystem, Upstream>,
    pub fetcher: Option<SignerId>,
    pub public: PublicPolicy,
}

/// A pin held: the digests of the index and the artifact the layout
/// holds (every-act-resolves-a-name-to-a-digest-first), no index for a
/// public package, which has none, and its upstream name where it was
/// read through the pull-through cache
/// (timber-reads-public-packages-through-a-pull-through-cache); and the
/// expired signers whose claims counted
/// (a-lapsed-signers-signature-is-made-and-expired).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldPin {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<Digest>,
    pub artifact: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<Name>,
    pub expired: Vec<SignerId>,
}

/// One pin's answer, held, absent, refused naming the claim found
/// wanting, or unreadable, the policy that judged it, none where it
/// was not judged (absent-refused-and-unreadable-are-three-answers,
/// a-layout-holds-only-versions-its-policy-satisfies), and the upstream
/// it was fetched from on this answer, none where it was read from the
/// store (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinAnswer {
    pub pin: Pinned,
    pub policy: Option<PolicyOf>,
    pub answer: SeamResult<HeldPin>,
    pub fetched: Option<Upstream>,
}

impl Serialize for PinAnswer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = answer_json(&self.answer);
        value["name"] = json!(self.pin.name);
        value["version"] = json!(self.pin.version);
        value["policy"] = json!(self.policy);
        if let Some(fetched) = &self.fetched {
            value["fetched"] = json!(fetched);
        }
        value.serialize(serializer)
    }
}

/// One range's answer: the name and range, the held version whose
/// manifest requires it, none for the checkout's own manifest, and the
/// version held for it, none where none within it was admitted, or the
/// projection's refusal to read it
/// (the-core-closes-a-layout-through-the-projection-and-the-store,
/// a-layout-holds-only-versions-its-policy-satisfies).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeAnswer {
    pub range: Requirement,
    pub by: Option<Pinned>,
    pub answer: SeamResult<Option<Version>>,
}

impl Serialize for RangeAnswer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = answer_json(&self.answer);
        value["name"] = json!(self.range.name);
        value["range"] = json!(self.range.range);
        value["by"] = json!(self.by);
        value.serialize(serializer)
    }
}

/// A layout rendered now: where, when, under which policy, every pin's
/// answer in the order pinned, every version judged for a range in the
/// order asked, and every range's answer in the order met
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// the-core-closes-a-layout-through-the-projection-and-the-store).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Refreshed {
    pub at: String,
    #[serde(with = "timber_seams::utc_text")]
    pub rendered_at: u64,
    pub policy: Under,
    pub pins: Vec<PinAnswer>,
    pub asked: Vec<PinAnswer>,
    pub ranges: Vec<RangeAnswer>,
}

/// A layout that could not be refreshed, left as it was: where, what it
/// holds, when it was last rendered and under which policy, from the
/// host's record, none of them where it was never rendered; and
/// `because`, what could not be read, with its source's own words
/// (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Kept {
    pub at: String,
    pub holds: Vec<HeldEntry>,
    #[serde(with = "timber_seams::utc_text::option")]
    pub rendered_at: Option<u64>,
    pub policy: Option<Under>,
    #[serde(serialize_with = "crate::one_error")]
    pub because: SeamError,
}

/// One layout's answer: refreshed, or kept as it was
/// (a-layout-holds-only-versions-its-policy-satisfies).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refresh {
    Refreshed(Refreshed),
    Kept(Kept),
}

/// One version a layout holds, as the record keeps it: its name and
/// version, its index's and its artifact's digests, or a public
/// package's artifact's digest and the upstream name it was read
/// through, with no index
/// (timber-reads-public-packages-through-a-pull-through-cache), and the
/// policy that judged it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldEntry {
    pub name: EcosystemName,
    pub version: Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<Digest>,
    pub artifact: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<Name>,
    pub policy: PolicyOf,
}

/// One version a layout's policy refused, as the record keeps it: its
/// name and version, its index's digest, or a public package's upstream
/// name with no index, the claim found wanting, and the policy that
/// refused it, none where none was found
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedEntry {
    pub name: EcosystemName,
    pub version: Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<Digest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<Name>,
    pub wanting: RequiredClaim,
    pub policy: Option<PolicyOf>,
}

/// The host's record of one layout: its ecosystem and place, when it was
/// rendered and under which policy, each version it holds and each its
/// policy refused. A pin the store does not name is not kept: the
/// lockfile and the store answer it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutRecord {
    pub ecosystem: Ecosystem,
    pub at: String,
    #[serde(
        serialize_with = "timber_seams::utc_text::serialize",
        deserialize_with = "timber_seams::moment::seconds"
    )]
    pub rendered_at: u64,
    pub policy: Under,
    pub held: Vec<HeldEntry>,
    pub refused: Vec<RefusedEntry>,
}

/// A layout held by one render, an exclusive lock on the host's file
/// beside its record, let go when this is dropped
/// (every-record-is-readable-with-no-timber-process-running).
#[derive(Debug)]
pub struct LayoutLock {
    _held: fs::File,
}

/// What the host keeps of a checkout's layouts, one file per layout,
/// readable with a file reader and no timber process, holding no
/// credential (timber-keeps-no-credential), and rebuilt by the next
/// sync (every-record-is-readable-with-no-timber-process-running).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layouts {
    dir: PathBuf,
}

impl Layouts {
    /// The record of the checkout `history` opens, under its own git
    /// directory, `timber/layouts/` there, since two worktrees pin
    /// apart and no push carries it
    /// (every-record-is-readable-with-no-timber-process-running).
    pub fn at(history: &History) -> Layouts {
        Layouts::open(history.git_dir().join("timber").join("layouts"))
    }

    /// The record kept in `dir`.
    pub fn open(dir: impl Into<PathBuf>) -> Layouts {
        Layouts { dir: dir.into() }
    }

    /// The directory the record is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The file the layout of `ecosystem` is kept in.
    pub fn path(&self, ecosystem: &Ecosystem) -> PathBuf {
        self.dir.join(format!("{ecosystem}.json"))
    }

    fn source(&self) -> Source {
        Source::host(&self.dir)
    }

    fn cannot(&self, path: &Path, e: io::Error) -> SeamError {
        SeamError::unreadable(
            &self.source(),
            path.display().to_string(),
            Some(e.to_string()),
        )
    }

    /// `record` kept as its layout's file, written beside it first and
    /// renamed over what was there, so a reader never sees half a record.
    pub fn write(&self, record: &LayoutRecord) -> SeamResult<()> {
        let path = self.path(&record.ecosystem);
        fs::create_dir_all(&self.dir).map_err(|e| self.cannot(&self.dir, e))?;
        let mut text = serde_json::to_string_pretty(record).expect("a record is plain data");
        text.push('\n');
        let beside = self
            .dir
            .join(format!(".{}.json.{}", record.ecosystem, std::process::id()));
        fs::write(&beside, text).map_err(|e| self.cannot(&beside, e))?;
        fs::rename(&beside, &path).map_err(|e| {
            let _ = fs::remove_file(&beside);
            self.cannot(&path, e)
        })
    }

    /// The layout of `ecosystem` held by one render at a time:
    /// `<ecosystem>.lock` beside its record, made where it is not there,
    /// locked exclusively, waiting while another process or thread holds
    /// it; unreadable naming the file with the system's words where it
    /// cannot be made or locked
    /// (every-record-is-readable-with-no-timber-process-running). A sync
    /// and a render on a miss each hold it from their first read to the
    /// record's write.
    pub fn lock(&self, ecosystem: &Ecosystem) -> SeamResult<LayoutLock> {
        fs::create_dir_all(&self.dir).map_err(|e| self.cannot(&self.dir, e))?;
        let path = self.dir.join(format!("{ecosystem}.lock"));
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| self.cannot(&path, e))?;
        file.lock().map_err(|e| self.cannot(&path, e))?;
        Ok(LayoutLock { _held: file })
    }

    /// The record of the layout of `ecosystem`: absent naming its file
    /// where none is kept; unreadable naming the file, with the parser's
    /// words where it is no record
    /// (absent-refused-and-unreadable-are-three-answers).
    pub fn read(&self, ecosystem: &Ecosystem) -> SeamResult<LayoutRecord> {
        let path = self.path(ecosystem);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(SeamError::absent(
                    &self.source(),
                    path.display().to_string(),
                ));
            }
            Err(e) => return Err(self.cannot(&path, e)),
        };
        serde_json::from_str(&text).map_err(|e| {
            SeamError::unreadable(
                &self.source(),
                path.display().to_string(),
                Some(e.to_string()),
            )
        })
    }
}

/// The attestations attached to `digest`, as the pin's own unreadable
/// answer where the store holds no such digest.
fn claims_of(store: &dyn Store, digest: &Digest) -> Pinning<Vec<Envelope>> {
    match store.claims_of(digest) {
        Ok(envelopes) => Ok(Ok(envelopes)),
        Err(SeamError::Absent(_)) => Ok(Err(SeamError::unreadable(
            &Source::new(Seam::Store, BOUND),
            format!("the claims of {digest}"),
            Some(format!("{digest} is not held")),
        ))),
        Err(not) => Err(not),
    }
}

/// `pin` read and judged, writing nothing: its answer, and the artifact
/// the layout takes where it is held.
fn judged(
    seams: &Seams,
    ask: &RenderAsk,
    pin: &Pinned,
) -> SeamResult<(PinAnswer, Option<Artifact>)> {
    let answered = |policy: Option<PolicyOf>, not: SeamError| {
        let answer = PinAnswer {
            pin: pin.clone(),
            policy,
            answer: Err(not),
            fetched: None,
        };
        Ok((answer, None))
    };
    let store = seams.store.as_ref();
    let located = match found(seams, ask, pin)? {
        Ok(PinRead::Owner(located)) => located,
        Ok(PinRead::Public(public)) => return judged_public(seams, ask, pin, public),
        Err(not) => return answered(None, not),
    };
    let on_index = match claims_of(store, &located.index)? {
        Ok(envelopes) => envelopes,
        Err(not) => return answered(None, not),
    };
    let on_artifact = match claims_of(store, &located.artifact.digest)? {
        Ok(envelopes) => envelopes,
        Err(not) => return answered(None, not),
    };
    let own = ask.own.as_ref();
    let publisher = Publisher::of(seams, &located.index);
    let (policy, required) = match policy_for(
        seams,
        own,
        &ask.trusted,
        &located.index,
        &on_index,
        &publisher,
    )? {
        Ok(found) => found,
        Err(not) => return answered(None, not),
    };
    let publishers = readers(own, &ask.trusted, ClaimKind::Provenance, None);
    match judge(
        seams,
        (&ask.branch, own.map(|own| &own.revision)),
        (&required, &publishers),
        &located,
        &on_index,
        &on_artifact,
        &publisher,
    )? {
        Ok(expired) => {
            let held = HeldPin {
                index: Some(located.index.clone()),
                artifact: located.artifact.digest.clone(),
                upstream: None,
                expired,
            };
            let answer = PinAnswer {
                pin: pin.clone(),
                policy: Some(policy),
                answer: Ok(held),
                fetched: None,
            };
            Ok((answer, Some(located.artifact)))
        }
        Err(not) => answered(Some(policy), not),
    }
}

/// `public`, a package read through the pull-through cache, judged under
/// the consumer's policy for upstream packages alone, never its layout
/// line, a publisher's or the layout's given, with its artifact's claims
/// alone and itself as the one artifact
/// (timber-reads-public-packages-through-a-pull-through-cache): its
/// `[upstream]` line where its file writes one; else its file's given, a
/// fetch by each signer it lets claim one; else, and for a claim naming
/// no signer, through the signers the host trusts, so a host consumes
/// what it fetched itself. A policy that cannot be read is the outer
/// answer.
fn judged_public(
    seams: &Seams,
    ask: &RenderAsk,
    pin: &Pinned,
    public: Public,
) -> SeamResult<(PinAnswer, Option<Artifact>)> {
    let Public {
        name,
        artifact,
        fetched,
    } = public;
    let answered = |policy: Option<PolicyOf>, not: SeamError| {
        let answer = PinAnswer {
            pin: pin.clone(),
            policy,
            answer: Err(not),
            fetched: fetched.clone(),
        };
        Ok((answer, None))
    };
    let on_artifact = match claims_of(seams.store.as_ref(), &artifact.digest)? {
        Ok(envelopes) => envelopes,
        Err(not) => return answered(None, not),
    };
    let own = ask.public.get(seams.policy.as_ref())?;
    let (policy, claims) = match &own {
        Some(own) if !own.given => (
            PolicyOf::UpstreamOwn {
                revision: own.revision.clone(),
            },
            own.claims.clone(),
        ),
        Some(own) => (
            PolicyOf::UpstreamGiven {
                revision: Some(own.revision.clone()),
            },
            own.claims.clone(),
        ),
        None => (
            PolicyOf::UpstreamGiven { revision: None },
            vec![RequiredClaim {
                kind: ClaimKind::Fetch,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: Vec::new(),
                asked_of: AskedOf::Every,
            }],
        ),
    };
    let required = read_through(own.as_ref(), &ask.trusted, claims);
    let publishers = readers(own.as_ref(), &ask.trusted, ClaimKind::Provenance, None);
    let located = Located {
        index: artifact.digest.clone(),
        artifact: artifact.clone(),
        artifacts: vec![artifact.clone()],
        revision: None,
    };
    match judge(
        seams,
        (&ask.branch, own.as_ref().map(|own| &own.revision)),
        (&required, &publishers),
        &located,
        &[],
        &on_artifact,
        &Publisher::of_no_one(seams, &artifact.digest),
    )? {
        Ok(expired) => {
            let held = HeldPin {
                index: None,
                artifact: artifact.digest.clone(),
                upstream: Some(name),
                expired,
            };
            let answer = PinAnswer {
                pin: pin.clone(),
                policy: Some(policy),
                answer: Ok(held),
                fetched: fetched.clone(),
            };
            Ok((answer, Some(artifact)))
        }
        Err(not) => answered(Some(policy), not),
    }
}

fn written(path: &Path, e: io::Error) -> SeamError {
    SeamError::unreadable(
        &Source::host(path),
        path.display().to_string(),
        Some(e.to_string()),
    )
}

/// `.timber/` under `tree`, with `.gitignore` holding `*` written where
/// it holds none, so the layouts ignore themselves to git and the
/// consumer's repository needs no line of its own.
fn ignored(tree: &Path) -> SeamResult<()> {
    let dir = tree.join(TIMBER_DIR);
    let ignore = dir.join(".gitignore");
    if ignore.is_file() {
        return Ok(());
    }
    fs::create_dir_all(&dir).map_err(|e| written(&dir, e))?;
    fs::write(&ignore, "*\n").map_err(|e| written(&ignore, e))
}

/// The layout `ask` names, rendered from the pins its policy admits, the
/// version held for each range, and the versions what is held requires,
/// and no other, under the layout's lock from the first pin's read to
/// the record's write
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// an-address-a-client-records-names-no-host-and-no-owner,
/// a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
/// the-core-closes-a-layout-through-the-projection-and-the-store). Every
/// version is resolved, its claims read and judged before anything is
/// written, in a fixed order, so the same store under the same policy
/// holds the same versions; a pin is asked of the store by its own name
/// alone, and a name's versions are listed only for a range nothing held
/// meets. A read its source answers unreadable or refused, the store's
/// or the projection's, is the answer, and nothing is written. Then
/// `.timber/` is made to ignore itself, the bound projection renders
/// exactly the held versions' artifacts at [`place`], so a version
/// refused now leaves the layout, and the layout's record is written; a
/// render or a record that fails is the answer.
pub fn render(seams: &Seams, layouts: &Layouts, ask: &RenderAsk) -> SeamResult<Refreshed> {
    let projection = seams.projection(&ask.ecosystem).ok_or_else(|| {
        SeamError::absent(
            &Source::new(Seam::Host, BOUND),
            format!("projection for {}", ask.ecosystem),
        )
    })?;
    let _held = layouts.lock(&ask.ecosystem)?;

    // 1: every pin, then every range and what is held requires, read and
    // judged, writing nothing.
    let mut closing = Closing {
        seams,
        projection,
        ask,
        pins: Vec::new(),
        asked: Vec::new(),
        ranges: Vec::new(),
        held: Vec::new(),
    };
    let mut newly = Vec::new();
    for pin in &ask.pins {
        let Pin::Version(pin) = pin else {
            continue;
        };
        if closing.pins.iter().any(|p| p.pin == *pin) {
            continue;
        }
        let (answer, artifact) = judged(seams, ask, pin)?;
        closing.pins.push(answer);
        if let Some(artifact) = artifact {
            newly.push(closing.held.len());
            closing.held.push((pin.clone(), artifact));
        }
    }
    let manifest = ask.pins.iter().filter_map(|pin| match pin {
        Pin::Range(range) => Some((range.clone(), None)),
        Pin::Version(_) => None,
    });
    closing.close(manifest.collect(), newly)?;

    // 2: the place, the render of exactly what is held, then the record.
    let Closing {
        pins,
        asked,
        ranges,
        held,
        ..
    } = closing;
    let at = place(&ask.tree, &ask.ecosystem).display().to_string();
    ignored(&ask.tree)?;
    let artifacts: Vec<Artifact> = held.into_iter().map(|(_, artifact)| artifact).collect();
    projection.render(Contents::Artifacts(&artifacts), &at)?;
    let policy = Under::of(ask.own.as_ref());
    let judged = || pins.iter().chain(&asked);
    layouts.write(&LayoutRecord {
        ecosystem: ask.ecosystem.clone(),
        at: at.clone(),
        rendered_at: ask.when,
        policy: policy.clone(),
        held: judged().filter_map(held_entry).collect(),
        refused: judged()
            .filter_map(|pin| refused_entry(&ask.ecosystem, pin))
            .collect(),
    })?;
    Ok(Refreshed {
        at,
        rendered_at: ask.when,
        policy,
        pins,
        asked,
        ranges,
    })
}

/// A layout being closed
/// (the-core-closes-a-layout-through-the-projection-and-the-store): every
/// pin's answer, every version judged for a range, every range's answer,
/// and the versions held, each with the artifact the layout takes, in the
/// order held.
struct Closing<'a> {
    seams: &'a Seams,
    projection: &'a dyn Projection,
    ask: &'a RenderAsk,
    pins: Vec<PinAnswer>,
    asked: Vec<PinAnswer>,
    ranges: Vec<RangeAnswer>,
    held: Vec<(Pinned, Artifact)>,
}

impl Closing<'_> {
    /// `level`'s ranges met, then, level by level, the ranges what each
    /// level newly held requires, from `newly`, the versions held so far
    /// that nothing has asked what they require, until a level holds
    /// nothing new, so nothing held requires a name the layout lacks. A
    /// version whose projection answers requires absent requires nothing.
    fn close(
        &mut self,
        mut level: Vec<(Requirement, Option<Pinned>)>,
        mut newly: Vec<usize>,
    ) -> SeamResult<()> {
        loop {
            for (range, by) in level {
                newly.extend(self.meet(range, by)?);
            }
            level = Vec::new();
            for at in newly.drain(..) {
                let (pinned, artifact) = &self.held[at];
                let required = match self.projection.requires(artifact) {
                    Ok(required) => required,
                    Err(SeamError::Absent(_)) => Vec::new(),
                    Err(not) => return Err(not),
                };
                level.extend(required.into_iter().map(|r| (r, Some(pinned.clone()))));
            }
            if level.is_empty() {
                return Ok(());
            }
        }
    }

    /// `range`, required by `by`, met, each name and range once: by a
    /// version of its name the layout holds that the projection answers
    /// is within it; otherwise by the newest of the store's listing of the
    /// name the projection answers within it that the policy admits,
    /// judged as a pin, which is held, its place among the held answered;
    /// held at none where none is. The projection's refusal to read the
    /// range is the range's answer.
    fn meet(&mut self, range: Requirement, by: Option<Pinned>) -> SeamResult<Option<usize>> {
        if self.ranges.iter().any(|r| r.range == range) {
            return Ok(None);
        }
        let holding: Vec<Version> = self
            .held
            .iter()
            .filter(|(pinned, _)| pinned.name == range.name)
            .map(|(pinned, _)| pinned.version.clone())
            .collect();
        if !holding.is_empty() {
            match self.within(&range, &holding)? {
                Ok(within) => {
                    if let Some(version) = within.into_iter().next() {
                        return Ok(self.answer(range, by, Ok(Some(version)), None));
                    }
                }
                Err(not) => return Ok(self.answer(range, by, Err(not), None)),
            }
        }
        let ecosystem = &self.ask.ecosystem;
        let listed = self.seams.store.versions(ecosystem, &range.name)?;
        let within = match listed.as_slice() {
            [] => Vec::new(),
            listed => match self.within(&range, listed)? {
                Ok(within) => within,
                Err(not) => return Ok(self.answer(range, by, Err(not), None)),
            },
        };
        for version in within {
            let pin = Pinned {
                name: range.name.clone(),
                version: version.clone(),
            };
            if self.pins.iter().chain(&self.asked).any(|p| p.pin == pin) {
                continue;
            }
            let (answer, artifact) = judged(self.seams, self.ask, &pin)?;
            self.asked.push(answer);
            if let Some(artifact) = artifact {
                return Ok(self.answer(range, by, Ok(Some(version)), Some((pin, artifact))));
            }
        }
        Ok(self.answer(range, by, Ok(None), None))
    }

    /// Those of `versions` the projection answers within `range`, newest
    /// first; its refusal as the range's own answer, and a read it cannot
    /// make the outer answer.
    fn within(&self, range: &Requirement, versions: &[Version]) -> Pinning<Vec<Version>> {
        match self.projection.satisfying(&range.range, versions) {
            Ok(within) => Ok(Ok(within)),
            Err(SeamError::Unreadable(u)) => Err(SeamError::Unreadable(u)),
            Err(not) => Ok(Err(not)),
        }
    }

    /// `range`'s answer kept, and `taken` held for it, its place among
    /// the held answered.
    fn answer(
        &mut self,
        range: Requirement,
        by: Option<Pinned>,
        answer: SeamResult<Option<Version>>,
        taken: Option<(Pinned, Artifact)>,
    ) -> Option<usize> {
        self.ranges.push(RangeAnswer { range, by, answer });
        let taken = taken?;
        self.held.push(taken);
        Some(self.held.len() - 1)
    }
}

fn held_entry(pin: &PinAnswer) -> Option<HeldEntry> {
    let held = pin.answer.as_ref().ok()?;
    Some(HeldEntry {
        name: pin.pin.name.clone(),
        version: pin.pin.version.clone(),
        index: held.index.clone(),
        artifact: held.artifact.clone(),
        upstream: held.upstream.clone(),
        policy: pin.policy.clone()?,
    })
}

/// `pin`'s refusal as the record keeps it, a public package's by its
/// upstream name in `ecosystem` and no index.
fn refused_entry(ecosystem: &Ecosystem, pin: &PinAnswer) -> Option<RefusedEntry> {
    let Err(SeamError::Refused(refusal)) = &pin.answer else {
        return None;
    };
    let Why::VersionWanting { index, wanting, .. } = &refusal.why else {
        return None;
    };
    let public = pin.policy.as_ref().is_some_and(PolicyOf::is_upstream);
    Some(RefusedEntry {
        name: pin.pin.name.clone(),
        version: pin.pin.version.clone(),
        index: (!public).then(|| index.clone()),
        upstream: public.then(|| upstream_name(ecosystem, &pin.pin.name, &pin.pin.version)),
        wanting: wanting.clone(),
        policy: pin.policy.clone(),
    })
}

/// The layout of `ecosystem` at `at` left as it was beside `because`,
/// what could not be read: what it holds, when it was last rendered and
/// under which policy, from the host's record; holding nothing and
/// never rendered where no record is kept. Where the record cannot be
/// read either, `because` is the answer.
pub fn kept(
    layouts: &Layouts,
    ecosystem: &Ecosystem,
    at: String,
    because: SeamError,
) -> SeamResult<Refresh> {
    let (holds, rendered_at, policy) = match layouts.read(ecosystem) {
        Ok(record) => (record.held, Some(record.rendered_at), Some(record.policy)),
        Err(SeamError::Absent(_)) => (Vec::new(), None, None),
        Err(_) => return Err(because),
    };
    Ok(Refresh::Kept(Kept {
        at,
        holds,
        rendered_at,
        policy,
        because,
    }))
}

/// The layout `ask` names rendered, or, where a read, the render or the
/// record could not be made, left as it was and answered from the host's
/// record (a-layout-holds-only-versions-its-policy-satisfies).
pub fn refresh(seams: &Seams, layouts: &Layouts, ask: &RenderAsk) -> SeamResult<Refresh> {
    match render(seams, layouts, ask) {
        Ok(refreshed) => Ok(Refresh::Refreshed(refreshed)),
        Err(because) => {
            let at = place(&ask.tree, &ask.ecosystem).display().to_string();
            kept(layouts, &ask.ecosystem, at, because)
        }
    }
}

/// What a render on a miss is asked: the branch and the revision a sync
/// with no argument takes in the checkout, the layout's ecosystem, the
/// checkout's working tree, the one version its client asked for and the
/// layout lacks, the signers the host trusts, its own and those its
/// bindings name, when, in seconds since the Unix epoch by the
/// asker's clock, since the core reads none, and the upstreams and the
/// signer of a fetch, as [`RenderAsk`] carries them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub ecosystem: Ecosystem,
    pub tree: PathBuf,
    pub pin: Pinned,
    pub trusted: Vec<NamedSigner>,
    pub when: u64,
    pub upstreams: BTreeMap<Ecosystem, Upstream>,
    pub fetcher: Option<SignerId>,
}

/// The artifact a record's entry names, rebuilt from its name, version
/// and digest; unreadable naming the record where they make no metadata.
fn rebuilt(layouts: &Layouts, ecosystem: &Ecosystem, entry: &HeldEntry) -> SeamResult<Artifact> {
    let meta = ArtifactMeta::new(ecosystem.clone(), entry.name.clone(), entry.version.clone())
        .map_err(|bad| {
            SeamError::unreadable(
                &layouts.source(),
                layouts.path(ecosystem).display().to_string(),
                Some(bad.to_string()),
            )
        })?;
    Ok(Artifact {
        digest: entry.artifact.clone(),
        meta,
    })
}

/// The one version `ask` names, which a served layout's client asked for
/// and the layout lacks, rendered into the layout where the policy admits
/// it (a-layout-holds-only-versions-its-policy-satisfies,
/// a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
/// Under the layout's lock: a version the record already holds is answered
/// held at once, a second request having raced the first; otherwise the
/// revision is checked landed, the consumer's own policy read at it, and
/// the one pin resolved and judged exactly as [`render`] judges a pin, so
/// it is judged under the consumer's layout line, else its publisher's,
/// else the given; and a public package read or fetched through the
/// pull-through cache and judged under the consumer's policy for upstream
/// packages, as a sync in the checkout would
/// (timber-reads-public-packages-through-a-pull-through-cache). Held, the layout is closed over it by the loop
/// [`render`] runs: what it requires, level by level, met by a version the
/// layout holds or held at the newest admitted version within it, a name
/// none of whose versions is admitted leaving the pin held and its refused
/// versions kept as a sync keeps them
/// (the-core-closes-a-layout-through-the-projection-and-the-store). Then
/// the projection renders the record's held artifacts, this one and those,
/// and the record is written with them added and the rest as they were.
/// Absent, refused naming the claim found wanting, or unreadable with the
/// source's own words, nothing is written. Only the one version, and the
/// names it requires that the layout lacks, are read from the store.
pub fn miss(
    seams: &Seams,
    history: &History,
    layouts: &Layouts,
    ask: &MissAsk,
) -> SeamResult<HeldPin> {
    let projection = seams.projection(&ask.ecosystem).ok_or_else(|| {
        SeamError::absent(
            &Source::new(Seam::Host, BOUND),
            format!("projection for {}", ask.ecosystem),
        )
    })?;
    let _held = layouts.lock(&ask.ecosystem)?;
    let record = match layouts.read(&ask.ecosystem) {
        Ok(record) => Some(record),
        Err(SeamError::Absent(_)) => None,
        Err(not) => return Err(not),
    };
    let entries = record.as_ref().map_or(&[][..], |r| r.held.as_slice());
    if let Some(entry) = entries
        .iter()
        .find(|e| e.name == ask.pin.name && e.version == ask.pin.version)
    {
        return Ok(HeldPin {
            index: entry.index.clone(),
            artifact: entry.artifact.clone(),
            upstream: entry.upstream.clone(),
            expired: Vec::new(),
        });
    }

    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let asked = AskedPolicy::of(seams, history, &landed);
    let own = own_policy(asked.policy(), &landed)?;
    let render_ask = RenderAsk {
        ecosystem: ask.ecosystem.clone(),
        pins: vec![Pin::Version(ask.pin.clone())],
        branch: ask.branch.clone(),
        own,
        trusted: ask.trusted.clone(),
        tree: ask.tree.clone(),
        when: ask.when,
        upstreams: ask.upstreams.clone(),
        fetcher: ask.fetcher.clone(),
        public: PublicPolicy::at(&landed, &asked),
    };
    let (answer, artifact) = judged(seams, &render_ask, &ask.pin)?;
    let held = answer.answer.clone()?;
    let artifact = artifact.expect("a pin held names its artifact");

    // Closed over what the layout holds by the loop render runs: what the
    // version requires, level by level, met by a version the layout holds
    // or the newest admitted within it
    // (the-core-closes-a-layout-through-the-projection-and-the-store).
    let holding = entries
        .iter()
        .map(|e| {
            let pin = Pinned {
                name: e.name.clone(),
                version: e.version.clone(),
            };
            Ok((pin, rebuilt(layouts, &ask.ecosystem, e)?))
        })
        .collect::<SeamResult<Vec<(Pinned, Artifact)>>>()?;
    let mut closing = Closing {
        seams,
        projection,
        ask: &render_ask,
        pins: vec![answer],
        asked: Vec::new(),
        ranges: Vec::new(),
        held: holding,
    };
    closing.held.push((ask.pin.clone(), artifact));
    let newly = vec![closing.held.len() - 1];
    closing.close(Vec::new(), newly)?;
    let Closing {
        pins,
        asked,
        held: holding,
        ..
    } = closing;

    let artifacts: Vec<Artifact> = holding.into_iter().map(|(_, artifact)| artifact).collect();
    let at = place(&ask.tree, &ask.ecosystem).display().to_string();
    ignored(&ask.tree)?;
    projection.render(Contents::Artifacts(&artifacts), &at)?;
    let (policy, mut held_entries, refused) = match record {
        Some(record) => (record.policy, record.held, record.refused),
        None => (Under::of(render_ask.own.as_ref()), Vec::new(), Vec::new()),
    };
    let judged = || pins.iter().chain(&asked);
    held_entries.extend(judged().filter_map(held_entry));
    let mut refused: Vec<RefusedEntry> = refused
        .into_iter()
        .filter(|r| !judged().any(|j| j.pin.name == r.name && j.pin.version == r.version))
        .collect();
    refused.extend(judged().filter_map(|pin| refused_entry(&ask.ecosystem, pin)));
    layouts.write(&LayoutRecord {
        ecosystem: ask.ecosystem.clone(),
        at,
        rendered_at: ask.when,
        policy,
        held: held_entries,
        refused,
    })?;
    Ok(held)
}

/// What sync asks of a checkout: the revision whose verdicts name the
/// cache entries and whose policy judges the layouts, the branch that
/// landed it, the checkout's working tree, when, in seconds since the Unix
/// epoch by the asker's clock, since the core reads none, the signers the
/// host trusts, its own and those its bindings name
/// (the-host-binds-its-seams-in-one-file), the repository the checkout
/// is of, by its landing's remote, or why the remote names none
/// (one-serving-process-answers-a-host), and the upstreams and the signer
/// of a fetch, as [`RenderAsk`] carries them
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckoutAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub tree: PathBuf,
    pub when: u64,
    pub trusted: Vec<NamedSigner>,
    pub repository: SeamResult<RepositoryName>,
    pub upstreams: BTreeMap<Ecosystem, Upstream>,
    pub fetcher: Option<SignerId>,
}

/// What sync answers of a checkout: the cache's entries as the cache
/// answers them, with each signed result it did not take, each layout of a projection that pins something, in
/// ecosystem order, and, for each of those layouts whose projection
/// serves it, the address its clients read it at, or why the repository
/// has none (one-serving-process-answers-a-host,
/// an-address-a-client-records-names-no-host-and-no-owner).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckoutSynced {
    pub branch: Branch,
    pub revision: Revision,
    pub entries: Vec<(BuildId, SeamResult<Filled>)>,
    pub not_taken: Vec<(Check, SeamError)>,
    /// Why the landing gives no result, as [`Synced`](crate::Synced) says it:
    /// it stops no layout.
    pub lacking: Option<SeamError>,
    pub layouts: Vec<(Ecosystem, SeamResult<Refresh>)>,
    pub served: BTreeMap<Ecosystem, SeamResult<String>>,
    /// Each key that timber does not know and that the policy of an
    /// older revision was read without, where a layout rests on it
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub unknown_keys: Vec<UnknownKey>,
}

impl CheckoutSynced {
    /// The address the layout of `ecosystem` is served at, or why there
    /// is none; `None` where its projection serves none
    /// (one-serving-process-answers-a-host).
    pub fn served(&self, ecosystem: &Ecosystem) -> Option<&SeamResult<String>> {
        self.served.get(ecosystem)
    }
}

impl Serialize for CheckoutSynced {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|(build, answer)| {
                let mut value = answer_json(answer);
                value["build"] = json!(build);
                value
            })
            .collect();
        let layouts: Vec<Value> = self
            .layouts
            .iter()
            .map(|(ecosystem, answer)| {
                let mut value = answer_json(answer);
                value["ecosystem"] = json!(ecosystem);
                value["served"] = self.served(ecosystem).map_or(Value::Null, answer_json);
                value
            })
            .collect();
        let mut value = json!({
            "branch": self.branch,
            "revision": self.revision,
            "entries": entries,
            "layouts": layouts,
        });
        if !self.not_taken.is_empty() {
            value["not_taken"] = not_taken_json(&self.not_taken);
        }
        if let Some(lacking) = &self.lacking {
            value["lacking"] = lacking_json(lacking);
        }
        if !self.unknown_keys.is_empty() {
            value["unknown_keys"] = json!(self.unknown_keys);
        }
        value.serialize(serializer)
    }
}

/// Every layout of the checkout `ask` names: each bound projection
/// asked what the working tree's lockfile pins and its manifest's
/// ranges, one answering absent passed over, so no layout of it is
/// rendered or recorded
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// an-address-a-client-records-names-no-host-and-no-owner,
/// a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
/// the-core-closes-a-layout-through-the-projection-and-the-store). The
/// consumer's policy is read at `landed` once, and only where something
/// is pinned, and judges every layout
/// (the-policy-is-read-from-a-landed-revision). A layout whose pins or
/// policy cannot be read is left as it was and answered from the
/// record; every other is rendered. Beside them, each key that `asked`,
/// the policy at `landed`, was read without for them.
pub fn layouts(
    seams: &Seams,
    record: &Layouts,
    landed: &Landed,
    asked: &AskedPolicy<'_>,
    ask: &CheckoutAsk,
) -> (Vec<(Ecosystem, SeamResult<Refresh>)>, Vec<UnknownKey>) {
    let tree = ask.tree.display().to_string();
    let mut pinned: Vec<(Ecosystem, SeamResult<Vec<Pin>>)> = Vec::new();
    for (ecosystem, projection) in &seams.projections {
        match projection.pinned(&tree) {
            Err(SeamError::Absent(_)) => continue,
            answer => pinned.push((ecosystem.clone(), answer)),
        }
    }
    let any = pinned
        .iter()
        .any(|(_, pins)| pins.as_ref().is_ok_and(|p| !p.is_empty()));
    let own = if any {
        own_policy(asked.policy(), landed)
    } else {
        Ok(None)
    };
    // The policy once read answers its keys from the same file, and where
    // it was not read no layout rests on it.
    let unknown_keys = match &own {
        Ok(Some(_)) => asked.unknown_keys().unwrap_or_default(),
        _ => Vec::new(),
    };
    let public = PublicPolicy::at(landed, asked);
    let layouts = pinned
        .into_iter()
        .map(|(ecosystem, pins)| {
            let answer = match (pins.as_ref(), &own) {
                (Err(because), _) | (Ok(_), Err(because)) => {
                    let at = place(&ask.tree, &ecosystem).display().to_string();
                    kept(record, &ecosystem, at, because.clone())
                }
                (Ok(pins), Ok(own)) => refresh(
                    seams,
                    record,
                    &RenderAsk {
                        ecosystem: ecosystem.clone(),
                        pins: pins.to_vec(),
                        branch: ask.branch.clone(),
                        own: own.clone(),
                        trusted: ask.trusted.clone(),
                        tree: ask.tree.clone(),
                        when: ask.when,
                        upstreams: ask.upstreams.clone(),
                        fetcher: ask.fetcher.clone(),
                        public: public.clone(),
                    },
                ),
            };
            (ecosystem, answer)
        })
        .collect();
    (layouts, unknown_keys)
}

/// Where the layout of `ecosystem` at `at` is served: its projection
/// asked once to serve the empty path, whose answer absent naming serving
/// says it serves none, `None`; otherwise the repository's address for
/// the ecosystem ([`layout_address`]), or the repository's own answer
/// where its remote names none
/// (sync-renders-each-ecosystems-own-layout-under-the-policy,
/// one-serving-process-answers-a-host,
/// an-address-a-client-records-names-no-host-and-no-owner). The probe
/// asks the core for no version.
fn served_at(
    seams: &Seams,
    ecosystem: &Ecosystem,
    at: &str,
    repository: &SeamResult<RepositoryName>,
) -> Option<SeamResult<String>> {
    let projection = seams.projection(ecosystem)?;
    let address = repository
        .as_ref()
        .map(|repository| layout_address(repository, ecosystem))
        .map_err(SeamError::clone);
    let base = match &address {
        Ok(address) => address.trim_end_matches('/').to_string(),
        Err(_) => format!("{}{ecosystem}", origin()),
    };
    serves(projection, at, &base).then_some(address)
}

/// Whether `projection` serves the layout at `at`: asked once to serve
/// the empty path under `base`, whose answer absent naming serving says
/// it serves none
/// (sync-renders-each-ecosystems-own-layout-under-the-policy). The probe
/// asks the core for no version and reads nothing but what the
/// projection reads to answer it.
pub fn serves(projection: &dyn Projection, at: &str, base: &str) -> bool {
    let probe = Request {
        method: "GET".into(),
        path: String::new(),
        base: base.to_string(),
    };
    let none = |pin: &Pinned| {
        Err(SeamError::absent(
            &Source::new(Seam::Host, BOUND),
            format!(
                "a render of {} {}, which a probe of serving asks for none",
                pin.name, pin.version
            ),
        ))
    };
    let layout = Layout { at: at.to_string() };
    !matches!(
        projection.serve(&layout, &probe, &none),
        Err(not) if not == no_serving(not.source())
    )
}

/// The one question sync asks of a checkout: the cache filled as the
/// cache fills it ([`sync`]), then the
/// checkout's layouts rendered under the policy at the same landed
/// revision, and each layout rendered or kept whose projection serves
/// it answered with its address
/// (a-layout-holds-only-versions-its-policy-satisfies,
/// an-address-a-client-records-names-no-host-and-no-owner,
/// one-serving-process-answers-a-host). A revision its branch has not
/// landed is the answer, before anything is read
/// (publish-refuses-a-revision-that-has-not-landed).
pub fn sync_checkout(
    seams: &Seams,
    history: &History,
    record: &Layouts,
    ask: &CheckoutAsk,
) -> SeamResult<CheckoutSynced> {
    let synced = sync(
        seams,
        history,
        &SyncAsk {
            branch: ask.branch.clone(),
            revision: ask.revision.clone(),
            at: ask.tree.display().to_string(),
        },
    )?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let asked = AskedPolicy::of(seams, history, &landed);
    let (layouts, unread) = layouts(seams, record, &landed, &asked, ask);
    let mut unknown_keys = synced.unknown_keys;
    also(&mut unknown_keys, unread);
    let served = layouts
        .iter()
        .filter_map(|(ecosystem, answer)| {
            let at = match answer {
                Ok(Refresh::Refreshed(refreshed)) => &refreshed.at,
                Ok(Refresh::Kept(kept)) => &kept.at,
                Err(_) => return None,
            };
            let served = served_at(seams, ecosystem, at, &ask.repository)?;
            Some((ecosystem.clone(), served))
        })
        .collect();
    Ok(CheckoutSynced {
        branch: synced.branch,
        revision: synced.revision,
        entries: synced.entries,
        not_taken: synced.not_taken,
        lacking: synced.lacking,
        layouts,
        served,
        unknown_keys,
    })
}
