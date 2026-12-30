//! The cache: a build's cache entry held in the store under its build
//! identity, the lowest level of trust, so any host whose build identity
//! matches reads what another host built. An entry is bytes and the name
//! `cache/<build identity>` at their digest, made from nothing, or, for a
//! file of a pushed folder, `cache/<build identity>-<digest>`; no other
//! name begins `cache/`. Writing one puts no manifest, attaches no claim
//! and moves no other name, so it offers nothing, and bytes an artifact
//! already holds are the one store object they were
//! (only-a-publish-makes-an-artifact-of-a-cache-entry). Sync fills a
//! checkout's cache from what a landed revision's passing verdicts name,
//! asking the policy only which signers' digests of files count, and
//! writing nothing to the store, and an entry that is gone is an answer,
//! never a refusal. No channel, index or policy names a cache entry.

use std::cell::OnceCell;

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    no_cache_entries, printable, Branch, BuildId, CacheEntry, Check, ClaimKind, Contents, Digest,
    Ecosystem, LandedResults, MisnamedClaim, NamedSigner, Outcome, Output, Policy, Refusal,
    Revision, Seam, SeamError, SeamResult, Seams, Source, UnknownKey, Verdict, Why,
};

/// The cache name's one spelling, the seams'
/// (a-channels-store-name-is-made-by-the-seams-one-function).
pub use timber_seams::{cache_name, cache_name_at, CACHE};

use crate::names;
use crate::results;
use crate::{
    answer_json, result_by, uncounted, AskedPolicy, At, History, Landed, Recorded, Requirement,
    Told, Uncounted, BOUND,
};

/// What a write answers: the entry packed, the projection that packed
/// it, and whether the store held it already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Written {
    pub entry: CacheEntry,
    pub projection: Ecosystem,
    /// None when this write made the name; the digest the name was at
    /// when it was held already, the same or another host's bytes.
    pub held_at: Option<Digest>,
    pub bytes_held_already: bool,
}

/// Whether `answer` is a projection saying it packs no cache entries,
/// which a write or a sync passes over.
pub(crate) fn packs_none<T>(answer: &SeamResult<T>) -> bool {
    matches!(answer, Err(not) if *not == no_cache_entries(not.source()))
}

/// The cache entry of `output` at `build`, packed with no version by the
/// first bound projection, in ecosystem order, that packs cache entries;
/// absent naming cache entries when none does, and nothing is written.
/// The bytes are put, then the name made from nothing; a name held
/// already, at these bytes or another host's, is answered held at the
/// digest it names, unmoved and with nothing retried
/// (a-name-moves-only-from-the-digest-it-is-expected-at). A pack that
/// answers metadata is refused before anything is put
/// (only-a-publish-makes-an-artifact-of-a-cache-entry).
pub fn write(seams: &Seams, output: &Output, build: &BuildId) -> SeamResult<Written> {
    let mut found = None;
    for (ecosystem, projection) in &seams.projections {
        let answer = projection.pack(output, build, None);
        if !packs_none(&answer) {
            found = Some((ecosystem, answer?));
            break;
        }
    }
    let Some((ecosystem, packed)) = found else {
        return Err(no_cache_entries(&Source::new(Seam::Projection, BOUND)));
    };
    if packed.meta.is_some() {
        return Err(SeamError::refused(
            &Source::new(Seam::Projection, ecosystem.as_str()),
            Why::Said,
            Some(format!(
                "{} was packed at {build} with no version and the answer names metadata",
                output.name
            )),
        ));
    }

    let digest = Digest::of(&packed.bytes);
    let put = seams.store.put_bytes(&packed.bytes)?;
    if put.digest != digest {
        return Err(SeamError::refused(
            &Source::new(Seam::Store, BOUND),
            Why::OtherBytes {
                expected: digest,
                answered: put.digest,
            },
            None,
        ));
    }
    let held_at = match seams.store.name(&cache_name(build), &digest, None) {
        Ok(()) => None,
        Err(SeamError::Refused(Refusal {
            why: Why::NameAt { at: Some(at) },
            ..
        })) => Some(at),
        Err(not) => return Err(not),
    };
    Ok(Written {
        entry: CacheEntry {
            build: build.clone(),
            digest,
        },
        projection: ecosystem.clone(),
        held_at,
        bytes_held_already: put.held_already,
    })
}

/// The signers that the policy lists at a landing's judging revision, read
/// the first time that a pass names a file and once.
pub(crate) struct Listed<'a> {
    /// The repository that each result has to be of.
    own: names::Own<'a>,
    policy: &'a dyn Policy,
    judging: &'a Revision,
    read: OnceCell<SeamResult<Vec<NamedSigner>>>,
}

impl<'a> Listed<'a> {
    pub(crate) fn at(
        seams: &'a Seams,
        policy: &'a dyn Policy,
        judging: &'a Revision,
    ) -> Listed<'a> {
        Listed {
            own: names::own(seams),
            policy,
            judging,
            read: OnceCell::new(),
        }
    }

    fn signers(&self) -> &SeamResult<Vec<NamedSigner>> {
        self.read.get_or_init(|| self.policy.signers(self.judging))
    }

    /// Whether `verdict` counts, as [`result_by`] tells every result
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    fn counts(&self, seams: &Seams, verdict: &Verdict) -> SeamResult<bool> {
        Ok(self.told(seams, Recorded::from(verdict))?.counts)
    }

    /// What [`result_by`] tells of `result` by the signers that the policy
    /// lists at the judging revision, whichever reading of the landing's
    /// results found it.
    pub(crate) fn told(&self, seams: &Seams, result: Recorded<'_>) -> SeamResult<Told> {
        let signers = self.signers().as_ref().map_err(SeamError::clone)?;
        result_by(&seams.signers, signers, &self.own, result)
    }

    /// Whether the policy lists a signer of a merge queue's results. One that
    /// lists none, or no policy, asks nothing of a result.
    pub(crate) fn asks_results(&self) -> SeamResult<bool> {
        match self.signers() {
            Ok(signers) => Ok(signers
                .iter()
                .any(|entry| entry.kinds.contains(&ClaimKind::Verdict))),
            Err(SeamError::Absent(_)) => Ok(false),
            Err(not) => Err(not.clone()),
        }
    }

    /// Why `verdict`, which the landing recorded, is not of this repository;
    /// none where it is. The policy is asked nothing.
    pub(crate) fn misnamed(&self, verdict: &Verdict) -> SeamResult<Option<MisnamedClaim>> {
        Recorded::from(verdict).misnamed(&self.own)
    }

    /// Those of `verdicts` that a provenance may carry, in their order: each
    /// that is of this repository, but a pass of another commit that stands by
    /// no replay of a signer whom the policy lets claim a verdict of its check. A reader of the
    /// provenance is shown no replay, so what it carries is the landing's own
    /// or stands for it
    /// (a-replay-counts-only-through-a-trusted-pass-for-its-key). Where the
    /// policy lists no signer of results, or there is none, no such replay is
    /// signed by one, so no pass of another commit is carried.
    pub(crate) fn carried(
        &self,
        seams: &Seams,
        verdicts: Vec<Verdict>,
    ) -> SeamResult<Vec<Verdict>> {
        let signers = match self.signers() {
            Ok(signers) => signers.as_slice(),
            Err(SeamError::Absent(_)) => &[],
            Err(not) => return Err(not.clone()),
        };
        let mut carried = Vec::new();
        for verdict in verdicts {
            if self.misnamed(&verdict)?.is_none()
                && Recorded::from(&verdict).stands(&seams.signers, signers, &self.own)?
            {
                carried.push(verdict);
            }
        }
        Ok(carried)
    }

    /// The first of `passes` that counts, whose build a publish takes; none
    /// where none does. A policy that lists no signer of results asks nothing
    /// of one but that it is of this repository, and the first such is taken.
    pub(crate) fn first_counted<'v>(
        &self,
        seams: &Seams,
        passes: &[&'v Verdict],
    ) -> SeamResult<Option<&'v Verdict>> {
        let by_results = self.asks_results()?;
        for pass in passes {
            let taken = match by_results {
                true => self.counts(seams, pass)?,
                false => self.misnamed(pass)?.is_none(),
            };
            if taken {
                return Ok(Some(pass));
            }
        }
        Ok(None)
    }

    /// Why each pass of `check` on `build` among `verdicts` that names files
    /// does not count, for a refusal over an entry that is not found; none where the
    /// policy does not answer, which is an answer of its own.
    pub(crate) fn uncounted(
        &self,
        seams: &Seams,
        (build, check): (&BuildId, &Check),
        verdicts: &[Verdict],
    ) -> Vec<Uncounted> {
        let naming = verdicts.iter().filter(|v| names_files(v, build, check));
        self.why_not(seams, naming, None)
    }

    /// Why `result` does not count, with what `requirement` lacks where there
    /// is one; none where it counts, and where the policy does not answer.
    pub(crate) fn why(
        &self,
        seams: &Seams,
        result: Recorded<'_>,
        requirement: Option<Requirement<'_>>,
    ) -> Option<Uncounted> {
        let signers = self.signers().as_ref().ok()?;
        uncounted(
            &seams.signers,
            &self.own,
            (self.judging, signers),
            requirement,
            result,
        )
    }

    /// Why each of `passes` that does not count does not, each answer once,
    /// with what `requirement` lacks where there is one.
    pub(crate) fn why_not<'v>(
        &self,
        seams: &Seams,
        passes: impl Iterator<Item = &'v Verdict>,
        requirement: Option<Requirement<'_>>,
    ) -> Vec<Uncounted> {
        let mut answers: Vec<Uncounted> = Vec::new();
        for pass in passes {
            let why = self.why(seams, Recorded::from(pass), requirement);
            answers.extend(why.filter(|why| !answers.contains(why)));
        }
        answers
    }
}

/// Whether `verdict` is a pass of `check` on `build` that names the files its
/// run pushed.
fn names_files(verdict: &Verdict, build: &BuildId, check: &Check) -> bool {
    verdict.outcome == Outcome::Pass
        && (&verdict.build, &verdict.check) == (build, check)
        && !verdict.files.is_empty()
}

/// The check whose passes choose the files of `build` for a sync, which is
/// told of no output: the one check that passes of the build are of. Where
/// they are of more and one names files, it is the one that a pass which
/// counts by `listed` is of, and refused where two checks' passes count, since
/// a build is one task's and nothing says whose. None where no pass is of it.
fn check_of<'v>(
    seams: &Seams,
    listed: &Listed<'_>,
    build: &BuildId,
    verdicts: &'v [Verdict],
) -> SeamResult<Option<&'v Check>> {
    let passes: Vec<&Verdict> = verdicts
        .iter()
        .filter(|v| v.outcome == Outcome::Pass && v.build == *build)
        .collect();
    let first = passes.first().map(|v| &v.check);
    let one = passes.iter().all(|v| Some(&v.check) == first);
    if one || passes.iter().all(|v| v.files.is_empty()) {
        return Ok(first);
    }
    let mut counted: Option<&Check> = None;
    for pass in passes {
        if counted == Some(&pass.check) || !listed.counts(seams, pass)? {
            continue;
        }
        if let Some(other) = counted {
            return Err(two_tasks(build, other, &pass.check));
        }
        counted = Some(&pass.check);
    }
    Ok(counted.or(first))
}

/// The refusal of the files of `build`, which passes of two checks name.
pub(crate) fn two_tasks(build: &BuildId, one: &Check, other: &Check) -> SeamError {
    SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::Said,
        Some(format!(
            "{} and {} both passed on the build {}, which is one task's, so nothing says whose \
             files are its own",
            printable(one.as_str()),
            printable(other.as_str()),
            printable(build.as_str())
        )),
    )
}

/// The digest of each file that a pass of `check` on `build` which counts by
/// `listed` names, in the order of `verdicts`; the policy is asked only where
/// a pass names one.
pub(crate) fn trusted<'v>(
    seams: &Seams,
    listed: &Listed<'_>,
    (build, check): (&BuildId, &Check),
    verdicts: &'v [Verdict],
) -> SeamResult<Vec<&'v Digest>> {
    let mut named = Vec::new();
    for verdict in verdicts {
        if names_files(verdict, build, check) && listed.counts(seams, verdict)? {
            named.extend(&verdict.files);
        }
    }
    Ok(named)
}

/// The digest that the cache entry of `build`, which `check` made, is at, for
/// a reader of a landing's `verdicts`. A pass of another check says nothing of
/// it. Where a pass of `check` on the build that counts by `listed`
/// names the files that its run pushed, it is the first of those digests
/// that a name of the build's entry is at, and an entry at any other bytes
/// is none of them. Absent where the store holds no such entry, and, with
/// the store asked nothing, where no such pass names a file: a name shows
/// where to look, and never proves the bytes
/// (a-pass-names-the-digest-of-each-file-its-check-made@57ec1c98b5a8).
pub(crate) fn find(
    seams: &Seams,
    listed: &Listed<'_>,
    (build, check): (&BuildId, &Check),
    verdicts: &[Verdict],
) -> SeamResult<Digest> {
    let store = &seams.store;
    let named = trusted(seams, listed, (build, check), verdicts)?;
    if named.is_empty() {
        return Err(SeamError::absent(
            &Source::new(Seam::Landing, BOUND),
            format!("a trusted result of {check} on {build} that names the file it made"),
        ));
    }
    for digest in &named {
        for name in [cache_name_at(build, digest), cache_name(build)] {
            match store.resolve(&name) {
                Ok(at) if at == **digest => return Ok(at),
                Ok(_) | Err(SeamError::Absent(_)) => {}
                Err(not) => return Err(not),
            }
        }
    }
    let digests: Vec<&str> = named.iter().map(|d| d.as_str()).collect();
    Err(SeamError::absent(
        &Source::new(Seam::Store, BOUND),
        format!("cache entry of {build} at {}", digests.join(" or ")),
    ))
}

/// What sync is asked: the revision whose verdicts name the entries, the
/// branch that landed it, and the checkout rendered into.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SyncAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub at: String,
}

/// What sync answers, per build identity a passing verdict names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Synced {
    pub branch: Branch,
    pub revision: Revision,
    /// Each build identity a passing verdict names, once, in the order
    /// the verdicts name them, with the answer for it: the digest and
    /// the projections that rendered it, or why not.
    pub entries: Vec<(BuildId, SeamResult<Filled>)>,
    /// The check of each signed result that the landing names or recorded and
    /// that is not taken, in the landing's order, with why: none of its entries
    /// is among `entries`.
    pub not_taken: Vec<(Check, SeamError)>,
    /// Why the landing gives no result, where the merge queue that made it is
    /// too old for its results to be read: `entries` is then empty.
    pub lacking: Option<SeamError>,
    /// Each key that timber does not know and that the policy of an older
    /// judging revision was read without, where its signers were asked
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub unknown_keys: Vec<UnknownKey>,
}

/// An entry rendered: its digest, and the projections that rendered it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Filled {
    pub digest: Digest,
    pub rendered: Vec<Ecosystem>,
}

impl Serialize for Synced {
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
        let mut value = json!({
            "branch": self.branch,
            "revision": self.revision,
            "entries": entries,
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

/// Each signed result not taken, as a program reads it: its answer, with its
/// check beside it.
pub(crate) fn not_taken_json(not_taken: &[(Check, SeamError)]) -> Value {
    not_taken
        .iter()
        .map(|(check, not)| {
            let mut value = answer_json(&Err::<(), _>(not.clone()));
            value["check"] = json!(check);
            value
        })
        .collect()
}

/// Why a landing gives no result, as a program reads it.
pub(crate) fn lacking_json(lacking: &SeamError) -> Value {
    answer_json(&Err::<(), _>(lacking.clone()))
}

/// The cache entries `ask.revision`'s passing verdicts name, each
/// rendered by itself at `ask.at` through every bound projection that
/// packs cache entries. The landing is asked first, and a revision its
/// branch has not landed is refused before the store is asked
/// (publish-refuses-a-revision-that-has-not-landed). A failed verdict's
/// build identity is not asked for, and a record of the landing's that could
/// not be read stops nothing, since the landing says that its gate passed. An
/// entry whose name the store does
/// not hold, or whose file no trusted pass names, is answered absent, and
/// every other entry is rendered all the same. Where the landing names signed results, its
/// verdicts are what a publish takes from them; where it recorded them itself,
/// each is held to this repository
/// (each-claim-that-timber-signs-names-its-repository-and-its-component). One
/// that is not taken is
/// answered beside the entries and stops no other; a landing that says nothing of
/// them after a landing that does, or that a later landing of its push names
/// them, is refused. A landing whose merge queue is too old for its results to
/// be read has no entry, and the answer says so. Sync asks the store only to resolve, and the
/// policy only for its signers at the judging revision, where a pass names
/// a file (only-a-publish-makes-an-artifact-of-a-cache-entry,
/// a-pass-names-the-digest-of-each-file-its-check-made).
pub fn sync(seams: &Seams, history: &History, ask: &SyncAsk) -> SeamResult<Synced> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let judging = landed.judging();
    let asked = AskedPolicy::of(seams, history, &judging);
    let listed = Listed::at(seams, asked.policy(), judging.revision());
    let mut builds: Vec<BuildId> = Vec::new();
    let mut not_taken = Vec::new();
    let mut lacking = None;
    let verdicts = match seams.landing.results_of(landed.revision(), None)? {
        LandedResults::Named(named) => results::each(seams, &listed, &landed, &named)
            .into_iter()
            .filter_map(|(check, answer)| answer.map_err(|not| not_taken.push((check, not))).ok())
            .collect(),
        LandedResults::Before => {
            let recorded = seams.landing.verdicts_of(landed.revision())?;
            lacking = recorded.lacking;
            let mut own = Vec::new();
            for verdict in recorded.verdicts {
                match listed.misnamed(&verdict)? {
                    None => own.push(verdict),
                    Some(misnamed) => not_taken.push((
                        verdict.check,
                        SeamError::refused(
                            &Source::new(Seam::Landing, BOUND),
                            Why::Misnamed(misnamed),
                            None,
                        ),
                    )),
                }
            }
            own
        }
        LandedResults::Silent { earlier } => {
            return Err(results::silent(landed.revision(), earlier))
        }
        LandedResults::LaterEntry { later } => {
            return Err(results::before_the_last(landed.revision(), later))
        }
        LandedResults::OfOthers => Vec::new(),
        LandedResults::Unread { why, .. } => return Err(why),
    };
    for verdict in &verdicts {
        if verdict.outcome == Outcome::Pass && !builds.contains(&verdict.build) {
            builds.push(verdict.build.clone());
        }
    }
    let entries = builds
        .into_iter()
        .map(|build| {
            let found = check_of(seams, &listed, &build, &verdicts).and_then(|check| {
                let check = check.expect("a pass names the build");
                find(seams, &listed, (&build, check), &verdicts)
            });
            let answer = found.and_then(|digest| {
                fill(
                    seams,
                    CacheEntry {
                        build: build.clone(),
                        digest,
                    },
                    &ask.at,
                )
            });
            (build, answer)
        })
        .collect();
    // The policy once read answers its keys from the same file, and one
    // that was not read is the answer of each entry that rests on it.
    let unknown_keys = match listed.read.get() {
        Some(Ok(_)) => asked.unknown_keys().unwrap_or_default(),
        _ => Vec::new(),
    };
    Ok(Synced {
        branch: ask.branch.clone(),
        revision: ask.revision.clone(),
        entries,
        not_taken,
        lacking,
        unknown_keys,
    })
}

/// `entry` rendered alone through every bound projection, passing over
/// each that packs no cache entries, so one bad entry refuses only
/// itself: the projections that rendered it, or the first other answer a
/// render gave; absent naming cache entries when none rendered it. Sync
/// and publish each fill a checkout with it
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
pub(crate) fn fill(seams: &Seams, entry: CacheEntry, at: &str) -> SeamResult<Filled> {
    let mut rendered = Vec::new();
    let mut first = None;
    for (ecosystem, projection) in &seams.projections {
        let answer = projection.render(Contents::CacheEntries(std::slice::from_ref(&entry)), at);
        if packs_none(&answer) {
            continue;
        }
        match answer {
            Ok(_) => rendered.push(ecosystem.clone()),
            Err(not) => {
                first.get_or_insert(not);
            }
        }
    }
    if let Some(not) = first {
        return Err(not);
    }
    if rendered.is_empty() {
        return Err(no_cache_entries(&Source::new(Seam::Projection, BOUND)));
    }
    Ok(Filled {
        digest: entry.digest,
        rendered,
    })
}
