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
    no_cache_entries, Branch, BuildId, CacheEntry, Check, ClaimKind, Contents, Digest, Ecosystem,
    Envelope, LandedResults, NamedSigner, Outcome, Output, Policy, Refusal, Revision, Seam,
    SeamError, SeamResult, Seams, Source, UnknownKey, Verdict, Why,
};

/// The cache name's one spelling, the seams'
/// (a-channels-store-name-is-made-by-the-seams-one-function).
pub use timber_seams::{cache_name, cache_name_at, CACHE};

use crate::results;
use crate::{answer_json, tell, AskedPolicy, At, History, Landed, Told, BOUND};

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
    policy: &'a dyn Policy,
    judging: &'a Revision,
    read: OnceCell<SeamResult<Vec<NamedSigner>>>,
}

impl<'a> Listed<'a> {
    pub(crate) fn at(policy: &'a dyn Policy, judging: &'a Revision) -> Listed<'a> {
        Listed {
            policy,
            judging,
            read: OnceCell::new(),
        }
    }

    /// Whether `verdict` counts: its signature is good, and the policy lists
    /// its signer for its check, as [`tell`] tells every claim
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    fn counts(&self, seams: &Seams, verdict: &Verdict) -> SeamResult<bool> {
        Ok(self.told(seams, &verdict.envelope, &verdict.check)?.counts)
    }

    /// What [`tell`] tells of `envelope` as a verdict of `check`.
    pub(crate) fn told(
        &self,
        seams: &Seams,
        envelope: &Envelope,
        check: &Check,
    ) -> SeamResult<Told> {
        let read = || self.policy.signers(self.judging);
        let signers = self.read.get_or_init(read).as_ref();
        tell(
            &seams.signers,
            signers.map_err(SeamError::clone)?,
            &envelope.digest(),
            envelope,
            Some(ClaimKind::Verdict),
            Some(check.clone()),
            None,
        )
    }
}

/// The digest that the cache entry of `build` is at, for a reader of a
/// landing's `verdicts`. Where a pass of the build that counts by `listed`
/// names the files that its run pushed, it is the first of those digests
/// that a name of the build's entry is at, and an entry at any other bytes
/// is none of them (a-pass-names-the-digest-of-each-file-its-check-made);
/// where none does, the digest that the build identity's own name is at.
/// Absent where the store holds no such entry.
pub(crate) fn find(
    seams: &Seams,
    listed: &Listed<'_>,
    build: &BuildId,
    verdicts: &[Verdict],
) -> SeamResult<Digest> {
    let store = &seams.store;
    let mut named: Vec<&Digest> = Vec::new();
    for verdict in verdicts {
        let names = verdict.outcome == Outcome::Pass
            && verdict.build == *build
            && !verdict.files.is_empty();
        if names && listed.counts(seams, verdict)? {
            named.extend(&verdict.files);
        }
    }
    if named.is_empty() {
        return store.resolve(&cache_name(build));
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
    /// The check of each signed result that the landing names and that is
    /// not taken, in the landing's order, with why: none of its entries is
    /// among `entries`.
    pub not_taken: Vec<(Check, SeamError)>,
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

/// The cache entries `ask.revision`'s passing verdicts name, each
/// rendered by itself at `ask.at` through every bound projection that
/// packs cache entries. The landing is asked first, and a revision its
/// branch has not landed is refused before the store is asked
/// (publish-refuses-a-revision-that-has-not-landed). A failed verdict's
/// build identity is not asked for. An entry whose name the store does
/// not hold is answered by what resolve answered, and every other entry
/// is rendered all the same. Where the landing names signed results, its
/// verdicts are what a publish takes from them, and one that is not taken is
/// answered beside the entries and stops no other; one that says nothing of
/// them after a landing that does is refused. Sync asks the store only to resolve, and the
/// policy only for its signers at the judging revision, where a pass names
/// a file (only-a-publish-makes-an-artifact-of-a-cache-entry,
/// a-pass-names-the-digest-of-each-file-its-check-made).
pub fn sync(seams: &Seams, history: &History, ask: &SyncAsk) -> SeamResult<Synced> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let judging = landed.judging();
    let asked = AskedPolicy::of(seams, history, &judging);
    let listed = Listed::at(asked.policy(), judging.revision());
    let mut builds: Vec<BuildId> = Vec::new();
    let mut not_taken = Vec::new();
    let verdicts = match seams.landing.results_of(landed.revision())? {
        LandedResults::Named(named) => results::each(seams, &listed, &landed, &named)
            .into_iter()
            .filter_map(|(check, answer)| answer.map_err(|not| not_taken.push((check, not))).ok())
            .collect(),
        LandedResults::Before => seams.landing.verdicts_of(landed.revision())?.verdicts,
        LandedResults::Silent { earlier } => {
            return Err(results::silent(landed.revision(), earlier))
        }
    };
    for verdict in &verdicts {
        if verdict.outcome == Outcome::Pass && !builds.contains(&verdict.build) {
            builds.push(verdict.build.clone());
        }
    }
    let entries = builds
        .into_iter()
        .map(|build| {
            let answer = find(seams, &listed, &build, &verdicts).and_then(|digest| {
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
