//! `timber publish`: one landed revision turned into a version of each
//! component it publishes, in this order: landed, rooted, moved, the
//! policy, declared, then for each component judged and built, claimed,
//! packed, put, attested, indexed, linked, named, recorded, answered
//! (publish-refuses-a-revision-that-has-not-landed,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! every-outputs-outcome-is-read-before-anything-is-offered,
//! the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed). Rooted
//! is the record's root read against the store's, a first root recorded
//! and a moved repository's history carried to the root bound before
//! anything is built. Moved is the store the drive's newest publish
//! record names read against the store bound, and where the two differ,
//! each cache entry a passing verdict of a branch's newest landing names
//! carried from the store left into the store bound
//! ([`crate::moved`];
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
//! The policy is the channels, the installations and what starts a publish
//! that the landed revision declares, handed to the drive store as the landing's
//! policy before the declarations are read, whatever the publish then
//! offers (timbers-records-are-events-of-its-store-for-each-drive); one
//! that cannot be read or held is answered apart and stops no component,
//! and the publish starts nothing it names
//! (the-core-starts-nothing-after-an-offer-or-a-landing). Declared is
//! what the landing is published under: the declarations at its judging
//! revision, the one whose gate judged it as its landing names it, or its
//! own where its landing names none
//! (the-policy-is-read-from-a-landed-revision,
//! a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
//! A carry alone reads them earlier, and hands them on. A judging revision
//! that holds no policy file declares no component, and declarations that
//! cannot be read or are refused are answered apart: each publishes no
//! component, and the policy recorded stands. A component that changed takes
//! the version of the newest merge that changed it and has its files built, at
//! that merge's commit and under its own judging revision, and the answer names
//! each later merge that waits ([`Waiting`];
//! a-publish-names-what-runs-it-as-an-apply-does). Where the
//! repository's file writes a policy for
//! layouts at the judging revision, the index carries it as the
//! publisher's layout-policy claim, attached before anything is named
//! (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
//! an-attestation-is-kept-only-beside-its-digest); the given is never
//! carried, and a consumer lays it beneath itself. The index then
//! carries the publish's link to its landing, signed as the party running
//! it: the landed revision and the digest of each verdict the landing
//! recorded for it, attached beside the index before anything is named,
//! and recorded whole with the publish; a link of the same signer and
//! body the index carries already is signed no second time
//! (every-publish-signs-a-link-to-its-landing,
//! timbers-records-are-events-of-its-store-for-each-drive). Each artifact is then
//! named by its ecosystem, its name and its version at the index, and the
//! version last, so a version the store names is always found by what a
//! lockfile pins (an-artifacts-name-points-at-its-versions-index). Where
//! the landing carries verdicts, the outputs come from the store and the
//! build makes nothing: each output's task, the check the declarations
//! name for it, finds its passing verdict and that verdict's build
//! identity; the cache entry of each output's build identity is rendered
//! into the working tree, and the build restores the output from it, with
//! no build tool. An output whose task no verdict is of, or whose entry
//! the store lacks, refuses the version before its name is claimed; a
//! publish never offers what its own host built in their place
//! (a-publish-runs-no-build-tool,
//! a-publish-with-verdicts-asks-the-build-seam-for-nothing,
//! a-host-pushes-only-the-cache-entries-of-its-own-tasks). Where the
//! landing commit names signed results, each provenance names the check that
//! made its output, and the result and the file that the output came from
//! (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch). A landing
//! with no verdicts builds on the publishing host only where the policy at
//! the judging revision lists no signer of results: the build ensures every
//! output and reports each. Where that policy lists one, an output with no
//! result refuses the version, and nothing is built
//! (timber-carries-sluices-signed-results-into-its-store).
//! An output is restored once before the name is claimed, so one that cannot be
//! claims none, and again after the notes, from its entry's own bytes, so no
//! command of the repository runs between that restore and its pack
//! (each-file-is-built-once-and-taken-everywhere-by-its-digest). A component
//! that declares no outputs asks the build nothing. The index names what
//! caused the version and the way it came
//! (each-version-carries-the-path-of-what-caused-it), read once the
//! outputs are offered. A publish offers and does nothing more: it never
//! accepts, promotes, moves a channel or reaches a target.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::cause::Cause;
use timber_seams::{
    artifact_name, printable, version_name, Act, Artifact, ArtifactMeta, Audience, Branch, BuildId,
    BuildTask, Bump, CacheEntry, Caused, Check, Claim, ClaimKind, Component, ComponentName,
    Declarations, DeclaredPolicy, Digest, Ecosystem, EcosystemName, Envelope, Executor, Held,
    IndexMeta, LandedResult, LandedResults, Link, Manifest, Mark, Name, Origin, Outcome, Output,
    OutputName, OutputTask, PackAt, Policy, Projection, Record, Refusal, Report, RepositoryName,
    Required, Revision, Runs, Seam, SeamError, SeamResult, Seams, SignerId, Source, Takes,
    UnknownKey, UnreadRecord, Verdict, Version, VersionNotes, VersionOutput, Why,
};

use timber_verify::provenance::{self, Notes};

use crate::cache::{fill, find, trusted, two_tasks, Listed};
use crate::carry::{self, Rooted};
use crate::cause::{combine, last_version, Takers, Unsaid, Visibility};
use crate::check;
use crate::heads;
use crate::moved::{moved, Moved};
use crate::names;
use crate::notes::{self, Rendered};
use crate::results;
use crate::stored;
use crate::waiting::{self, NotBuilt, Waiting};
use crate::{
    also, answer_json, channels_at, claim, declared_judged, derive, layout_policy_body,
    layout_policy_claims, makes_versions, noted_of, paths_hold, policy_at, policy_channels_at,
    recorded, touched, AskedPolicy, At, Carried, DeclaredAt, Derived, FromResult, History, Judging,
    Landed, MadeBy, Provenance, Refusing, Requirement, Tag, Versioned, VersionsOf,
    ACCEPTANCE_TABLE, BOUND, LOCAL, NOTES, REPOSITORY,
};

/// What a publish is asked: the revision, the branch that landed it, the
/// one component to publish or every one the landing touched
/// (a-version-is-derived-for-one-declared-component), the identity of the
/// party running it, which signs
/// (timber-signs-only-what-its-own-party-observed), the store as the
/// host's bindings name it, which the record keeps
/// (the-host-binds-its-seams-in-one-file), and the working tree the
/// landing's cache entries are rendered into
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks), and the moment
/// of the act, in seconds since the Unix epoch, which a refusal is
/// recorded at, so the core reads no clock; and, for what caused each
/// version (each-version-carries-the-path-of-what-caused-it), the random
/// digits that the mark of a component with none is made from, so the core
/// makes nothing by chance, and whether anyone can read the repository, or
/// why that is not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub branch: Branch,
    pub revision: Revision,
    pub component: Option<ComponentName>,
    pub signer: SignerId,
    pub store: Source,
    pub tree: String,
    pub at: u64,
    /// The drive the asker named for the command, none where it named none,
    /// which the command that an answer gives names again.
    pub drive: Option<String>,
    pub fresh_mark: Mark,
    pub visibility: SeamResult<Visibility>,
}

/// A publish's answer: the root it recorded or the history it carried,
/// none where it wrote nothing of a root; the policy it handed the
/// drive store, or why it handed none; the declarations it published
/// under, or why it read none, and then no component; the keys that either
/// policy was read without; then per component,
/// in the order they declare them, what it published or why it did not;
/// neither the policy's answer nor one component's stops the next
/// (a-version-is-derived-for-one-declared-component,
/// a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Publish {
    pub rooted: Option<Rooted>,
    /// The move of the store this publish read and each cache entry it
    /// carried, none where the store did not move.
    pub moved: Option<Moved>,
    pub policy: SeamResult<DeclaredPolicy>,
    pub declarations: SeamResult<DeclaredAt>,
    /// Each key that timber does not know and that the policy of an older
    /// revision was read without: the landing's own, and its judging
    /// revision's
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub unknown_keys: Vec<UnknownKey>,
    pub components: Vec<(ComponentName, SeamResult<Published>)>,
    /// What it says of each component whose newest merge has no version, in
    /// the same order, beside the component's answer: a version of an earlier
    /// merge, the refusal of the newest, or [`Published::Waiting`].
    pub waiting: Vec<Waiting>,
}

/// What a component's publish answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "published", rename_all = "snake_case")]
pub enum Published {
    /// The version its index is named by, the index, its link to its
    /// landing, every artifact with its claims, and the store it was
    /// offered to.
    Version {
        component: ComponentName,
        version: Version,
        tag: String,
        revision: Revision,
        branch: Branch,
        index: Digest,
        /// The link attached beside the index, this publish's or the one
        /// of the same signer and body it found there
        /// (every-publish-signs-a-link-to-its-landing).
        link: Attached,
        artifacts: Vec<PublishedArtifact>,
        /// The notes the index names; none for an index that
        /// names none
        /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
        #[serde(skip_serializing_if = "Option::is_none")]
        notes: Option<PublishedNotes>,
        store: Source,
        /// What caused the version
        /// (each-version-carries-the-path-of-what-caused-it).
        #[serde(flatten)]
        caused: Said,
    },
    /// The landing leaves every path of the component as the revision of
    /// `last`, the tag it is unchanged since, holds it, and no tag names
    /// the revision: nothing was claimed, ensured or offered
    /// (a-components-paths-hold-every-file-its-release-is-built-from).
    Unchanged {
        component: ComponentName,
        last: Option<String>,
    },
    /// No merge that waits for the component's next version has its files, and
    /// that is no fault of the merge that the publish was started for
    /// ([`Waiting::fault`]): nothing was claimed or offered. `last` is the
    /// component's newest tag.
    Waiting {
        component: ComponentName,
        last: Option<String>,
    },
}

/// What a publish says of what caused a version
/// (each-version-carries-the-path-of-what-caused-it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Said {
    /// The causes as the version's index names them.
    pub causes: Vec<Cause>,
    /// Whether the version is a cause itself; none for an index held
    /// already that names no cause.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own: Option<bool>,
    /// Each version its bumps took; none told for an index held already,
    /// for which no commit is read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub takes: Vec<Taken>,
    /// Each merge that git could not make again, counted as a change of
    /// the version's own.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unmerged: Vec<Unmerged>,
    /// Why the index names no cause.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsaid: Option<Unsaid>,
}

/// A version that a bump took, and why what caused it is not known, which
/// makes the bump a change of the new version's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Taken {
    #[serde(flatten)]
    pub takes: Takes,
    #[serde(
        serialize_with = "crate::an_error",
        skip_serializing_if = "Option::is_none"
    )]
    pub unread: Option<SeamError>,
}

/// A merge that git could not make again, and its answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unmerged {
    pub revision: Revision,
    #[serde(serialize_with = "crate::one_error")]
    pub why: SeamError,
}

/// An artifact a publish offered: its digest, its bytes' digest, its
/// ecosystem and name there, the name the store holds it under by those
/// and its version (an-artifacts-name-points-at-its-versions-index),
/// the output and the build identity it came from, whether its
/// projection promises the same bytes again, and every claim this
/// publish attached to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PublishedArtifact {
    pub digest: Digest,
    pub bytes: Digest,
    pub ecosystem: Ecosystem,
    pub name: EcosystemName,
    pub store_name: Name,
    pub output: OutputName,
    pub build: BuildId,
    pub same_again: bool,
    pub claims: Vec<Attached>,
}

/// A version's notes as a publish answers them: their artifact's
/// digest, their bytes' digest, their text, and every claim this host
/// attached to them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PublishedNotes {
    pub digest: Digest,
    pub bytes: Digest,
    pub text: String,
    pub claims: Vec<Attached>,
}

/// A claim attached: its kind, its signer, its envelope's digest and the
/// digest it is attached to
/// (an-attestation-is-kept-only-beside-its-digest).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Attached {
    pub kind: ClaimKind,
    pub signer: SignerId,
    pub envelope: Digest,
    pub on: Digest,
}

impl Serialize for Publish {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let components: Vec<Value> = self
            .components
            .iter()
            .map(|(component, answer)| {
                let mut value = answer_json(answer);
                value["component"] = json!(component);
                if let Some(waiting) = self.waiting.iter().find(|w| w.component == *component) {
                    value["waiting"] = json!(waiting);
                }
                value
            })
            .collect();
        let mut value = json!({
            "policy": answer_json(&self.policy),
            "declarations": answer_json(&self.declarations),
            "components": components,
        });
        if let Some(rooted) = &self.rooted {
            value["rooted"] = json!(rooted);
        }
        if let Some(moved) = &self.moved {
            value["moved"] = json!(moved);
        }
        if !self.unknown_keys.is_empty() {
            value["unknown_keys"] = json!(self.unknown_keys);
        }
        value.serialize(serializer)
    }
}

fn bound(seam: Seam) -> Source {
    Source::new(seam, BOUND)
}

/// Publishes `ask.revision`
/// (publish-refuses-a-revision-that-has-not-landed,
/// publish-offers-only-what-the-verdicts-name-and-moves-nothing,
/// every-outputs-outcome-is-read-before-anything-is-offered,
/// the-version-is-derived-from-history-after-the-landing,
/// the-version-is-derived-and-claimed-before-anything-is-packed). The
/// landing is asked first and its no ends the publish before anything
/// else is read; then the root:
/// a move read and a moved repository's history carried before any
/// component is derived, built, claimed or offered, its refusal the
/// publish's; then the move of the store, read from the drive's newest
/// publish record, and each cache entry a branch's newest landing names
/// carried into the bound store where the store moved, any answer of the
/// carry but held, absent or made the publish's ([`crate::moved`]); then
/// the policy the landed revision declares, its channels
/// and its installations, is handed to the drive store, whatever the ask names,
/// and answered apart: one that cannot be read or held stops no component
/// and is recorded as no refusal
/// (timbers-records-are-events-of-its-store-for-each-drive,
/// absent-refused-and-unreadable-are-three-answers); then the
/// declarations are read at the judging revision the landing names, or at
/// the landed one where it names none, unless a carry read them already,
/// and one that declares no component, or whose declarations cannot be
/// read, publishes none; then each component
/// the ask names, or the landing touched, is published in the order they
/// declare them, one the ask names and they lack absent. Each version's index carries its link to its
/// landing, signed after the layout policy and before any name is made
/// (every-publish-signs-a-link-to-its-landing). Each version
/// published is recorded through the drive store with its link once its name
/// moved to its index, and each refusal, of the publish, of its declarations
/// or of one component, is
/// recorded as a refusal of the act `publish` after its answer is made
/// ([`recorded`]; timbers-records-are-events-of-its-store-for-each-drive).
pub fn publish(seams: &Seams, history: &History, ask: &Ask) -> SeamResult<Publish> {
    let answer = publishing(seams, history, ask);
    let refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: Some(ask.revision.clone()),
        component: ask.component.clone(),
        ..Refusing::of(Act::Publish, ask.at)
    };
    recorded(seams, answer, refusing)
}

/// The publish `ask` names, its whole refusal unrecorded; none of a branch that
/// makes no versions ([`makes_versions`]), before anything else is read.
fn publishing(seams: &Seams, history: &History, ask: &Ask) -> SeamResult<Publish> {
    makes_versions(seams.landing.as_ref(), &ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let judging = landed.judging();
    let asked = AskedPolicy::of(seams, history, &landed);
    let judged = AskedPolicy::of(seams, history, &judging);
    let root = carry::root(
        seams,
        history,
        asked.policy(),
        judged.policy(),
        &landed,
        &judging,
    )?;
    // The carry rests on the drive's record and the landing alone, so it
    // runs whether or not the declarations can be read.
    let moved = moved(seams, &ask.store)?;
    // The keys that each policy was read without, asked with it, so a
    // policy that cannot be read stops only what rests on it
    // (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
    let mut unknown_keys = Vec::new();
    let policy = asked.unknown_keys().and_then(|keys| {
        also(&mut unknown_keys, keys);
        policy(seams, asked.policy(), &landed)
    });
    let declared = match root.declared {
        Some(declared) => Ok(declared),
        None => recorded(
            seams,
            declared_judged(judged.policy(), &judging),
            Refusing {
                branch: Some(ask.branch.clone()),
                revision: Some(ask.revision.clone()),
                component: ask.component.clone(),
                ..Refusing::of(Act::Publish, ask.at)
            },
        ),
    };
    let declared = declared.and_then(|declared| {
        also(&mut unknown_keys, judged.unknown_keys()?);
        Ok(declared)
    });
    let mut waiting = Vec::new();
    let (declarations, components) = match declared {
        Ok(declared) => {
            let components = match &declared.declarations {
                Some(d) => components(
                    seams,
                    history,
                    ask,
                    (&landed, &judging),
                    (judged.policy(), d),
                    (&mut waiting, &mut unknown_keys),
                )?,
                None => Vec::new(),
            };
            (Ok(declared.at), components)
        }
        Err(not) => (Err(not), Vec::new()),
    };
    Ok(Publish {
        rooted: root.rooted,
        moved,
        policy,
        declarations,
        unknown_keys,
        components,
        waiting,
    })
}

/// Each component the ask names, or the landing touched, published under
/// `declared`, the declarations that `policy` gives at `judging`, in the
/// order they declare them; the one the ask names absent, naming the judging
/// revision, where they declare no such component. What the landing changed
/// and each version's history are read at the landed revision. A component that
/// changed takes the version of its newest merge that is built
/// ([`newest_built`]): `waiting` gets what is said of the merges after it, and
/// `unknown_keys` each key that an earlier merge's policy was read without.
fn components(
    seams: &Seams,
    history: &History,
    ask: &Ask,
    (landed, judging): (&Landed, &Judging),
    (policy, declared): (&dyn Policy, &Declarations),
    (waiting, unknown_keys): (&mut Vec<Waiting>, &mut Vec<UnknownKey>),
) -> SeamResult<Vec<(ComponentName, SeamResult<Published>)>> {
    let of = VersionsOf::branch(seams.landing.as_ref(), landed.branch())?;
    let versions: Vec<Derived> = match &ask.component {
        Some(name) => match declared.components.iter().find(|c| c.name == *name) {
            Some(component) => {
                vec![derive(history, landed, &of, &declared.rule, component)?]
            }
            None => {
                let absent = SeamError::absent(
                    &Source::history(LOCAL),
                    format!("component {name} in the policy at {}", judging.revision()),
                );
                return Ok(vec![(name.clone(), Err(absent))]);
            }
        },
        None => touched(history, landed, &of, declared)?,
    };

    let mut run = Run::of(
        (seams, history, ask),
        (landed, judging, &of),
        (policy, declared),
    );
    Ok(versions
        .into_iter()
        .map(|derived| match derived {
            Derived::Unchanged {
                component, last, ..
            } => {
                let refusing = Refusing {
                    branch: Some(ask.branch.clone()),
                    revision: Some(ask.revision.clone()),
                    component: Some(component.clone()),
                    version: last.as_ref().map(|t| Version::new(t.version.to_string())),
                    ..Refusing::of(Act::Publish, ask.at)
                };
                let answer = recorded(seams, unchanged(seams, &component, last), refusing);
                (component, answer)
            }
            Derived::Versioned(versioned) => {
                let component = versioned.component.clone();
                let (answer, waits) = newest_built(&mut run, &versioned, unknown_keys);
                waiting.extend(waits);
                (component, answer)
            }
        })
        .collect())
}

/// What a publish of one merge came to for a component.
enum Tried {
    Of(Result<Published, NotMade>),
    /// The merge leaves the component as an earlier version holds it, so
    /// nothing waits at it or before it.
    Nothing,
    /// The policy that judged the merge declares no such component.
    Undeclared,
}

/// A merge that no version was made of: its revision, the version it would
/// take, and why it was not made. Where that is a file that it lacks, `missing`
/// is why each such file was not built, empty where one should have been.
struct NotMade {
    revision: Revision,
    version: Version,
    not: SeamError,
    missing: Option<Vec<NotBuilt>>,
}

impl NotMade {
    /// Why a merge at `revision` made no `versioned`: the policy that judged it
    /// declares no such component. No file of it is missing.
    fn undeclared(versioned: &Versioned, revision: &Revision) -> NotMade {
        let words = format!(
            "the policy that judged {revision} declares no component {}",
            versioned.component
        );
        NotMade {
            revision: revision.clone(),
            version: versioned.version.clone(),
            not: SeamError::refused(&Source::new(Seam::Policy, BOUND), Why::Said, Some(words)),
            missing: None,
        }
    }

    /// Its answer, once the refusal of `component` is recorded.
    fn recorded(self, run: &Run<'_>, component: &ComponentName) -> SeamError {
        let refusing = Refusing {
            branch: Some(run.ask.branch.clone()),
            revision: Some(self.revision),
            component: Some(component.clone()),
            version: Some(self.version),
            ..Refusing::of(Act::Publish, run.ask.at)
        };
        let answer: SeamResult<()> = recorded(run.seams, Err(self.not.clone()), refusing);
        answer.err().unwrap_or(self.not)
    }
}

/// The version of the newest merge that changed a component since its newest
/// version and at which each of its files is built, made at that merge under
/// the policy that judged it; and, where a newer merge changed it too, what is
/// said of those that wait (a-publish-names-what-runs-it-as-an-apply-does,
/// a-version-holds-every-file-built-for-its-own-merge). `versioned` is what the
/// revision asked for takes: one whose name is claimed there is finished there.
/// Only a missing file passes a merge over, or a policy that judged it and
/// declares no such component; any other answer is the component's. One with no
/// version yet is [`first_version`]'s.
fn newest_built(
    run: &mut Run<'_>,
    versioned: &Versioned,
    unknown_keys: &mut Vec<UnknownKey>,
) -> (SeamResult<Published>, Option<Waiting>) {
    let name = &versioned.component;
    let line = if versioned.claimed {
        Ok(None)
    } else {
        waiting::line(run.history, run.landed, run.of, run.component_of(name)).map(Some)
    };
    let line = match line {
        Ok(Some(line)) if line.newest.is_none() => {
            return first_version(run, versioned, &line, unknown_keys);
        }
        Ok(Some(line)) if !line.waits.is_empty() => line,
        // Claimed already, or changed by no commit of the line, as where a
        // merge took one side whole: the revision asked for stands alone.
        Ok(_) => {
            let answer = run.tried(versioned, false);
            return (answer.map_err(|not| not.recorded(run, name)), None);
        }
        Err(not) => return (Err(not), None),
    };

    // The newest merge that changed the component, where it has no version, and
    // whether the publish was started for it.
    let mut newest: Option<(bool, NotMade)> = None;
    let mut last = None;
    for n in &line.waits {
        let first = newest.is_none();
        let tried = match landing_of(run, &line.revisions, *n, first) {
            Ok(None) => continue,
            Ok(Some((at, _))) if last == Some(at) => continue,
            Ok(Some((at, landed))) => {
                last = Some(at);
                match landed {
                    None => Ok((at, Tried::Of(run.tried(versioned, first)))),
                    Some(landed) => {
                        at_merge(run, &landed, name, first, unknown_keys).map(|tried| (at, tried))
                    }
                }
            }
            Err(not) => Err(not),
        };
        let (at, tried) = match tried {
            Ok((at, Tried::Undeclared)) => {
                let merged = &line.revisions[at];
                newest.get_or_insert_with(|| (false, NotMade::undeclared(versioned, merged)));
                continue;
            }
            Ok((_, Tried::Nothing)) => break,
            Ok((at, Tried::Of(tried))) => (at, Ok(tried)),
            Err(not) => (0, Err(not)),
        };
        let answer = match tried {
            Ok(Err(not)) if not.missing.is_some() => {
                newest.get_or_insert_with(|| (at == 0 || unmarked(run), not));
                continue;
            }
            Ok(Ok(version)) => {
                let waits = newest.map(|newest| waits_said(run, name, &line, newest, Some(at)));
                return (Ok(version), waits);
            }
            Ok(Err(not)) => not.recorded(run, name),
            Err(not) => not,
        };
        let waits = newest.map(|newest| waits_said(run, name, &line, newest, None));
        return (Err(answer), waits);
    }

    let Some(newest) = newest else {
        let answer = run.tried(versioned, false);
        return (answer.map_err(|not| not.recorded(run, name)), None);
    };
    none_made(run, name, &line, newest)
}

/// The first version of a component that has none: all of its files changed
/// since its last version, as there is none, so any merge whose policy declares
/// it can be its first, whatever that merge changed. It is made at the newest
/// of them, up to the revision asked for, at which each file is built, and at
/// none from before the declaration
/// (a-components-paths-hold-every-file-its-release-is-built-from). Where a file
/// is missing, the publish was started for the merge that should have it where
/// that merge changed the component, or is the first whose policy declares it.
fn first_version(
    run: &mut Run<'_>,
    versioned: &Versioned,
    line: &waiting::Line,
    unknown_keys: &mut Vec<UnknownKey>,
) -> (SeamResult<Published>, Option<Waiting>) {
    let name = &versioned.component;
    let not = match run.tried(versioned, true) {
        Ok(version) => return (Ok(version), None),
        Err(not) if not.missing.is_none() => return (Err(not.recorded(run, name)), None),
        Err(not) => not,
    };
    let changed = match line.waits.first() {
        Some(n) => landing_of(run, &line.revisions, *n, true),
        None => Ok(None),
    };
    let (changed, earlier) = match (changed, declared_before(run, &line.revisions, name)) {
        (Ok(changed), Ok(earlier)) => (matches!(changed, Some((0, _))), earlier),
        (Err(unread), _) | (_, Err(unread)) => return (Err(unread), None),
    };
    let newest = (changed || earlier.is_empty() || unmarked(run), not);

    for (at, landed) in &earlier {
        let answer = match at_merge(run, landed, name, false, unknown_keys) {
            Ok(Tried::Of(Ok(version))) => {
                let later = line.waits.iter().any(|n| n < at);
                let waits = later.then(|| waits_said(run, name, line, newest, Some(*at)));
                return (Ok(version), waits);
            }
            Ok(Tried::Of(Err(not))) if not.missing.is_some() => continue,
            Ok(Tried::Of(Err(not))) => not.recorded(run, name),
            Ok(Tried::Nothing | Tried::Undeclared) => break,
            Err(not) => not,
        };
        let waits = waits_said(run, name, line, newest, None);
        return (Err(answer), Some(waits));
    }
    none_made(run, name, line, newest)
}

/// The landings of `line` before its first whose policy declares `component`,
/// the newest first, each with where it is on the line. It ends at the first
/// commit whose own policy declares none, or the first landing that such a one
/// judged. An entry before the last of its push is none.
fn declared_before(
    run: &Run<'_>,
    line: &[Revision],
    component: &ComponentName,
) -> SeamResult<Vec<(usize, Landed)>> {
    let (landing, policy) = (run.seams.landing.as_ref(), run.seams.policy.as_ref());
    let holds = |of: &Declarations| of.components.iter().any(|c| c.name == *component);
    let mut landings = Vec::new();
    for (at, revision) in line.iter().enumerate().skip(1) {
        if !holds(&policy.declarations(revision)?) {
            break;
        }
        if let LandedResults::LaterEntry { .. } = landing.results_of(revision, None)? {
            continue;
        }
        let Some(landed) = landed_at(run, revision)? else {
            continue;
        };
        let judged = declared_judged(policy, &landed.judging())?.declarations;
        if !judged.as_ref().is_some_and(holds) {
            break;
        }
        landings.push((at, landed));
    }
    Ok(landings)
}

/// The landing of `revision` on the branch that `run` is of, or none where the
/// branch has not landed it by itself.
fn landed_at(run: &Run<'_>, revision: &Revision) -> SeamResult<Option<Landed>> {
    match Landed::check(run.seams.landing.as_ref(), run.landed.branch(), revision) {
        Ok(landed) => Ok(Some(landed)),
        Err(SeamError::Refused(Refusal {
            why: Why::NotLanded { .. },
            ..
        })) => Ok(None),
        Err(not) => Err(not),
    }
}

/// Whether the revision that `run` is of says nothing of where its push began,
/// as a plain commit does, so those since the newest version are one push.
fn unmarked(run: &Run<'_>) -> bool {
    let said = run.seams.landing.results_of(run.landed.revision(), None);
    !run.judging.named() && matches!(said, Ok(LandedResults::Before))
}

/// The answer of a component that a publish made no version of, and what it
/// says of the merges that wait: the fault of `newest`, where it is one.
fn none_made(
    run: &Run<'_>,
    component: &ComponentName,
    line: &waiting::Line,
    newest: (bool, NotMade),
) -> (SeamResult<Published>, Option<Waiting>) {
    let waits = waits_said(run, component, line, newest, None);
    let answer = match waits.fault() {
        Some(fault) => Err(fault.clone()),
        None => Ok(Published::Waiting {
            component: component.clone(),
            last: line.newest.as_ref().map(|tag| tag.name.clone()),
        }),
    };
    (answer, Some(waits))
}

/// What is said of the merges on `line` that wait for the next version of
/// `component`, those after `made`, the one whose version was made. `newest` is
/// why the newest has none, and whether the publish was started for the merge
/// that changed the component there. A fault is recorded as the refusal that it
/// is.
fn waits_said(
    run: &Run<'_>,
    component: &ComponentName,
    line: &waiting::Line,
    (by_this_merge, not): (bool, NotMade),
    made: Option<usize>,
) -> Waiting {
    let merges = line.waits.iter().filter(|n| made.is_none_or(|m| **n < m));
    let mut waiting = Waiting {
        component: component.clone(),
        by_this_merge,
        first: line.newest.is_none() && made.is_none(),
        merges: merges.map(|n| line.revisions[*n].clone()).collect(),
        missing: not.not.clone(),
        not_built: not.missing.clone().unwrap_or_default(),
    };
    if waiting.fault().is_some() {
        waiting.missing = not.recorded(run, component);
    }
    waiting
}

/// The landing that brought in the change of the commit at `n` of `line`, the
/// newest first, and where on it that is: the commit itself, or the next above
/// it that is a landing and the last of its push, whose results are of the
/// whole push. The first of the line is the revision that `run` is of, which
/// comes with no landing of its own. None where `all` is not asked for and the
/// landing names no signed result, so it has no file.
fn landing_of(
    run: &Run<'_>,
    line: &[Revision],
    n: usize,
    all: bool,
) -> SeamResult<Option<(usize, Option<Landed>)>> {
    let landing = run.seams.landing.as_ref();
    for at in (1..=n).rev() {
        match landing.results_of(&line[at], None)? {
            LandedResults::LaterEntry { .. } => continue,
            LandedResults::Named(named) if named.is_empty() && !all => return Ok(None),
            _ => {}
        }
        if let Some(landed) = landed_at(run, &line[at])? {
            return Ok(Some((at, Some(landed))));
        }
    }
    Ok(Some((0, None)))
}

/// A publish of `component` at `landed`, an earlier merge than the one that
/// `run` is of, under the declarations of the policy that judged it, as a
/// publish that is asked for it makes it. `why` is [`Run::tried`]'s.
fn at_merge(
    run: &Run<'_>,
    landed: &Landed,
    component: &ComponentName,
    why: bool,
    unknown_keys: &mut Vec<UnknownKey>,
) -> SeamResult<Tried> {
    let (seams, history) = (run.seams, run.history);
    let judging = landed.judging();
    let judged = AskedPolicy::of(seams, history, &judging);
    let Some(declared) = declared_judged(judged.policy(), &judging)?.declarations else {
        return Ok(Tried::Undeclared);
    };
    also(unknown_keys, judged.unknown_keys()?);
    let mut components = declared.components.iter();
    let Some(of) = components.find(|c| c.name == *component) else {
        return Ok(Tried::Undeclared);
    };
    match derive(history, landed, run.of, &declared.rule, of)? {
        Derived::Versioned(versioned) if !versioned.claimed => {
            let at = (landed, &judging, run.of);
            let mut run = Run::of((seams, history, run.ask), at, (judged.policy(), &declared));
            Ok(Tried::Of(run.tried(&versioned, why)))
        }
        _ => Ok(Tried::Nothing),
    }
}

/// Whether `not` refuses a version for a file of it that is not built: no
/// result of its check, a check or a build that did not pass, or a result or a
/// file that the store lacks.
fn lacks_a_file(not: &SeamError) -> bool {
    matches!(
        not,
        SeamError::Refused(Refusal {
            why: Why::Unchecked { .. }
                | Why::NotPassed { .. }
                | Why::NotInStore { .. }
                | Why::ResultNotStored { .. }
                | Why::NoResults { .. },
            ..
        })
    )
}

/// `not`, the refusal of a component for an entry or a signed result that the
/// store lacks, saying besides that `store` is the one asked and that the run
/// of the checks left neither there. A computer with a layout of its own meets
/// this for a landing whose checks ran on another.
fn asked_of(not: SeamError, store: &Source) -> SeamError {
    with_words(
        not,
        format!(
            "timber asked the store {}. The run of the checks pushed to another store, or did \
             not push: publish on a computer that binds the store it pushed to",
            store.profile
        ),
    )
}

/// The refusal of `component` for its `output`, made by `built`, of which no
/// trusted result names the file, in one line with what a repository sets so
/// that one does, and which landing is then published: a later one that leaves
/// the component as it is asks for this merge's files again. No earlier merge
/// is taken in its place, since each lacks the same
/// (a-pass-names-the-digest-of-each-file-its-check-made@57ec1c98b5a8).
fn no_digest(component: &ComponentName, output: &OutputName, built: &Built) -> SeamError {
    let Built { build, check, .. } = built;
    SeamError::refused(
        &bound(Seam::Landing),
        Why::Said,
        Some(format!(
            "{output} from {build}: no trusted result of {check} names the file that it made, \
             so timber takes none from the store. Write push = \"timber push {{folder}}\" under \
             [cache] in .config/sluice.toml, list who signs the result under [signers.<name>] in \
             timber's policy with kinds = [\"verdict\"] and checks = [\"{check}\"], and use a \
             sluice later than 0.150.1. Once that has landed, the next landing that changes \
             {component} is published"
        )),
    )
}

/// `not` with `words` after its source's own, where it is a refusal.
fn with_words(not: SeamError, words: String) -> SeamError {
    let SeamError::Refused(refusal) = not else {
        return not;
    };
    let said = match refusal.said {
        Some(said) => format!("{said}. {words}"),
        None => words,
    };
    SeamError::Refused(Refusal {
        said: Some(said),
        ..refusal
    })
}

/// `component` answered unchanged since `last`, the tag whose revision
/// the landing leaves its paths as, once that tag's version is published.
/// A publish record of the tag's name and revision in the drive store
/// shows it, being a publish's last write, and no registry is read,
/// whichever the record names
/// (a-published-version-stays-where-it-was-published). Where the drive
/// store holds no such record, the bound store shows it by holding the
/// version under its name or, as a publish before version names carried
/// their component named it, under the bare tag. A tag whose version
/// neither shows, its publish stopped after its claim, refuses the
/// component [`Why::Unpublished`] naming the tag and its revision: the
/// name is never claimed again at another revision, and never passed
/// over in silence
/// (a-stopped-publish-is-finished-by-its-own-run-or-passed-by-the-next-version,
/// a-gate-check-fails-what-it-cannot-read). Any other answer of the
/// drive store or of the bound store is the component's.
fn unchanged(seams: &Seams, component: &ComponentName, last: Option<Tag>) -> SeamResult<Published> {
    if let Some(tag) = &last {
        if published_index(seams, component, tag)?.is_none() {
            return Err(SeamError::refused(
                &bound(Seam::Store),
                Why::Unpublished {
                    name: tag.name.clone(),
                    revision: tag.revision.clone(),
                },
                None,
            ));
        }
    }
    Ok(Published::Unchanged {
        component: component.clone(),
        last: last.map(|t| t.name),
    })
}

/// The index of the version of `component` claimed as `tag`, where it is
/// published: its record's in the drive store, with no registry read, else
/// the one that a name of the bound store is at; none where neither shows
/// it.
pub(crate) fn published_index(
    seams: &Seams,
    component: &ComponentName,
    tag: &Tag,
) -> SeamResult<Option<Digest>> {
    let recorded = stored::records(seams, component)?
        .into_iter()
        .rev()
        .find(|p| p.tag == tag.name && p.revision == tag.revision);
    if let Some(record) = recorded {
        return Ok(Some(record.index));
    }
    let bare = version_name(&ComponentName::new(REPOSITORY), &tag.name);
    for name in [version_name(component, &tag.name), bare] {
        match seams.store.resolve(&name) {
            Ok(index) => return Ok(Some(index)),
            Err(SeamError::Absent(_)) => {}
            Err(not) => return Err(not),
        }
    }
    Ok(None)
}

/// The policy the landed revision declares, its channels and its
/// installations as the policy seam answers them at it
/// (the-policy-is-read-from-a-landed-revision), the branch's own channel that a
/// pattern makes among them, each channel with its
/// gate: the claims each version requires, an absent acceptance requiring
/// none as a check of a move reads it
/// (each-check-of-a-move-works-out-the-acceptance), and the channel's
/// policy at the same revision (a-stores-gate-records-use-the-gates-words);
/// with what the policy names to start the repository's publish
/// (a-publish-names-what-runs-it-as-an-apply-does);
/// handed to the drive store as the policy of that revision and its branch;
/// the policy seam's or the drive store's answer where it cannot be read or
/// held. It starts nothing the policy names
/// (the-core-starts-nothing-after-an-offer-or-a-landing).
fn policy(seams: &Seams, asked: &dyn Policy, landed: &Landed) -> SeamResult<DeclaredPolicy> {
    let revision = landed.revision();
    let channels = policy_channels_at(asked, landed)?;
    let installations = asked.installations(revision)?;
    let acceptance = match asked.policy_for(revision, &Audience::Acceptance) {
        Ok(required) => required.claims().to_vec(),
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    let publish = asked.release(revision)?.publish;
    let policy = DeclaredPolicy::of(
        landed.branch().clone(),
        revision.clone(),
        &channels,
        &installations,
        &acceptance,
        publish,
        |channel| asked.policy_for(revision, &Audience::Channel(channel.clone())),
    )?;
    seams.drive_store.record(&Record::Policy(policy.clone()))?;
    heads::after(seams);
    Ok(policy)
}

/// One publish's state across its components: the policy at the judging
/// revision, as the publish reads it; the verdicts that the landing recorded,
/// read once for the revision, or those of the signed results that its commit
/// names, read once for each set of checks that a component takes; the signers whose passes' digests of files count, read at the
/// judging revision
/// (a-pass-names-the-digest-of-each-file-its-check-made); the cache entry
/// that the store holds of each build identity an output came from, each
/// resolved once, and only where there are verdicts
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks); the policy
/// for layouts, read once at the judging revision where an index is put
/// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim),
/// the publishing repository, read once before the first pack
/// (every-claim-names-its-revision-and-its-build,
/// an-artifacts-name-points-at-its-versions-index), and the reader of
/// what each bump took, which reads each index once
/// (each-version-carries-the-path-of-what-caused-it).
struct Run<'a> {
    seams: &'a Seams,
    history: &'a History,
    ask: &'a Ask,
    landed: &'a Landed,
    /// Whose versions the landing's branch makes.
    of: &'a VersionsOf,
    judging: &'a Judging,
    declared: &'a Declarations,
    policy: &'a dyn Policy,
    recorded: Option<SeamResult<Read>>,
    named: BTreeMap<BTreeSet<Check>, SeamResult<Read>>,
    listed: Listed<'a>,
    found: BTreeMap<BuildId, (Check, SeamResult<Option<Digest>>)>,
    layout: Option<SeamResult<Required>>,
    repository: Option<SeamResult<Option<RepositoryName>>>,
    takers: Takers<'a>,
    /// The repository that each claim is signed for, and that one already
    /// made is read for.
    own: names::Own<'a>,
    /// The policy file that judged each version, which each of its
    /// provenances names.
    judged_by: OnceCell<SeamResult<Digest>>,
}

/// The verdicts of the landed revision, and, where its landing commit names
/// signed results, the one that each verdict is from, in the same order.
/// Where it names none, each record of the landing's own that could not be
/// read, which is none of the verdicts and stops nothing where a pass counts:
/// the landing says that its gate passed, and timber does not judge the gate
/// a second time.
#[derive(Clone, Default)]
struct Read {
    verdicts: Vec<Verdict>,
    named: Vec<LandedResult>,
    /// Whether the landing commit names a signed result of any check.
    names_results: bool,
    unread: Vec<UnreadRecord>,
    /// Why the landing gives no result, where the merge queue that made it is
    /// too old for its results to be read.
    lacking: Option<SeamError>,
}

impl Read {
    /// Why no pass counts, beside a refusal that says so: the merge queue too
    /// old for its results to be read, and each record of the landing's own
    /// that could not be; none where each was read.
    fn unread(&self) -> Option<String> {
        let lacking = self.lacking.as_ref().map(|not| not.to_string());
        let words: Vec<String> = lacking.into_iter().chain(self.records()).collect();
        (!words.is_empty()).then(|| words.join("; "))
    }

    /// `not`, the build's own answer, with why it was asked to make what the
    /// landing gives no result of, where an older merge queue is why.
    fn asked_for(&self, mut not: SeamError) -> SeamError {
        let said = match &mut not {
            SeamError::Refused(refused) => &mut refused.said,
            SeamError::Unreadable(unreadable) => &mut unreadable.said,
            SeamError::Absent(_) => return not,
        };
        if let Some(lacking) = &self.lacking {
            let words = said.take().into_iter().chain([lacking.to_string()]);
            *said = Some(words.collect::<Vec<_>>().join("; "));
        }
        not
    }

    /// Each record of the landing's own that could not be read.
    fn records(&self) -> Option<String> {
        let words: Vec<String> = self
            .unread
            .iter()
            .map(|record| printable(&record.why.to_string()))
            .collect();
        (!words.is_empty()).then(|| {
            format!(
                "a record that could not be read counts for nothing: {}",
                words.join("; ")
            )
        })
    }
}

/// The build that an output came from, the task that made it, whose passes
/// alone choose the build and its files, and every verdict naming the build.
struct Built {
    build: BuildId,
    check: Check,
    naming: Vec<Verdict>,
}

/// An output with what the build reported or restored of it, the
/// ecosystem and projection that pack it, and the verdicts naming its
/// build that its provenance carries ([`Listed::carried`]), and what its
/// provenance says that its file came from ([`Run::made_by`]).
struct Judged<'a> {
    name: OutputName,
    report: Report,
    ecosystem: Ecosystem,
    projection: &'a dyn Projection,
    made_by: Option<MadeBy>,
    verdicts: Vec<Verdict>,
}

/// An output that a passing verdict names, judged and not yet restored: its
/// task, the ecosystem and projection that pack it, the build it came from,
/// the cache entry of it that the store holds, and the verdicts that its
/// provenance carries.
struct Checked<'a> {
    handed: OutputTask,
    ecosystem: Ecosystem,
    projection: &'a dyn Projection,
    built: Built,
    entry: CacheEntry,
    verdicts: Vec<Verdict>,
}

/// An output packed as an artifact: the bytes, the metadata the
/// projection gave them, and whether it promised the same bytes again.
struct PackedArtifact {
    bytes: Vec<u8>,
    meta: ArtifactMeta,
    same_again: bool,
}

impl<'a> Run<'a> {
    /// A publish's state at `landed`, judged at `judging` by `policy`, which
    /// gives `declared` there, with nothing read yet.
    fn of(
        (seams, history, ask): (&'a Seams, &'a History, &'a Ask),
        (landed, judging, of): (&'a Landed, &'a Judging, &'a VersionsOf),
        (policy, declared): (&'a dyn Policy, &'a Declarations),
    ) -> Run<'a> {
        Run {
            seams,
            history,
            ask,
            landed,
            of,
            judging,
            declared,
            policy,
            recorded: None,
            named: BTreeMap::new(),
            listed: Listed::at(seams, policy, judging.revision()),
            found: BTreeMap::new(),
            layout: None,
            repository: None,
            takers: Takers::new(seams.stores.as_ref()),
            own: names::own(seams),
            judged_by: OnceCell::new(),
        }
    }

    /// The component `name` as the declarations give it.
    fn component_of(&self, name: &ComponentName) -> &'a Component {
        let mut components = self.declared.components.iter();
        components
            .find(|c| c.name == *name)
            .expect("a derived component is a declared one")
    }

    /// `versioned` published, or why not. A version refused for a file that it
    /// lacks says why the file was not built where `why` asks for it. One whose
    /// name is claimed is never one to pass over for an earlier merge, which
    /// would take the same name.
    fn tried(&mut self, versioned: &Versioned, why: bool) -> Result<Published, NotMade> {
        let not = match self.component(versioned) {
            Ok(published) => return Ok(published),
            Err(
                not @ SeamError::Refused(Refusal {
                    why: Why::ResultNotStored { .. },
                    ..
                }),
            ) => asked_of(not, &self.ask.store),
            Err(not) => not,
        };
        let claimed = || self.history.tag_at(&versioned.name);
        let mut not_made = NotMade {
            revision: self.landed.revision().clone(),
            version: versioned.version.clone(),
            missing: (lacks_a_file(&not) && claimed() == Ok(None)).then(Vec::new),
            not,
        };
        if why && not_made.missing.is_some() {
            match self.not_built(self.component_of(&versioned.component)) {
                Ok(not_built) => not_made.missing = Some(not_built),
                Err(unread) => {
                    let words = format!(
                        "whether the branch's policy names a check that builds it is not known: \
                         {unread}"
                    );
                    not_made.not = with_words(not_made.not, words);
                }
            }
        }
        Err(not_made)
    }

    /// Why each output of `component` that has no file has none, where no
    /// check was to have built it: the branch's policy names none that makes
    /// it, or the one that does runs after the merge and has not ended. Empty
    /// where any file should be there, and where a record that could not be
    /// read may be of it. A landing with no policy of checks says nothing.
    fn not_built(&mut self, component: &Component) -> SeamResult<Vec<NotBuilt>> {
        let should_be = Ok(Vec::new());
        let Ok(read) = self.verdicts(component) else {
            return should_be;
        };
        if read.unread().is_some() {
            return should_be;
        }
        let (landing, revision) = (&self.seams.landing, self.landed.revision());
        let mut not_built = Vec::new();
        for output in &component.outputs {
            let handed = self.declared.task_of(output);
            let check = match self.by_task(&handed, &read) {
                Ok(built) => match self.entry(&built) {
                    Ok(Some(_)) => continue,
                    _ => return should_be,
                },
                Err(SeamError::Refused(Refusal {
                    why:
                        Why::Unchecked {
                            task: Some(task), ..
                        },
                    ..
                })) => Check::new(task.as_str()),
                Err(_) => return should_be,
            };
            let branch = self.landed.branch();
            let output = output.clone();
            match landing.runs(branch, self.judging.revision(), revision, &check) {
                Ok(Runs::Never) => not_built.push(NotBuilt::NoCheck { output, check }),
                Ok(Runs::After) => {
                    let ended = landing.checks_at(revision)?;
                    let of_it = ended.verdicts.iter().any(|v| v.check == check);
                    if of_it || !ended.unread.is_empty() {
                        return should_be;
                    }
                    not_built.push(NotBuilt::NotEnded { output, check });
                }
                Ok(Runs::Before) | Err(SeamError::Absent(_)) => return should_be,
                Err(not) => return Err(not),
            }
        }
        Ok(not_built)
    }

    /// The checks whose results the release of `component` takes: the task of
    /// each of its outputs, and each check whose verdict the policy at the
    /// judging revision requires of a version, of one that a channel of the
    /// component takes, or of a layout. A policy that names no such claims
    /// requires none. What the version itself needs, the claims required of
    /// each version and of a layout, is the answer where it cannot be read. A
    /// channel's table is needed by its moves alone, so the channels that
    /// cannot be read, all or one, ask nothing here and stop no version; the
    /// publish answers the landing's own policy apart
    /// (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
    fn checks_of(&self, component: &Component) -> SeamResult<BTreeSet<Check>> {
        let outputs = component.outputs.iter();
        let mut checks: BTreeSet<Check> = outputs
            .filter_map(|output| self.declared.task_of(output).task)
            .map(|task| Check::new(task.as_str()))
            .collect();
        let verdicts = |required: &Required| -> Vec<Check> {
            let claims = required.claims().iter();
            let of_checks = claims.filter(|claim| claim.kind == ClaimKind::Verdict);
            of_checks.filter_map(|claim| claim.check.clone()).collect()
        };
        for audience in [Audience::Acceptance, Audience::Layout] {
            match policy_at(self.policy, self.judging, &audience) {
                Ok(required) => checks.extend(verdicts(&required)),
                Err(SeamError::Absent(_)) => {}
                Err(not) => return Err(not),
            }
        }
        let channels = channels_at(self.policy, self.judging).unwrap_or_default();
        let of_it = channels.into_iter().map(|declared| declared.channel);
        let of_it = of_it.filter(|channel| match &channel.component {
            Some(name) => *name == component.name,
            None => true,
        });
        for channel in of_it {
            let audience = Audience::Channel(channel);
            if let Ok(required) = policy_at(self.policy, self.judging, &audience) {
                checks.extend(verdicts(&required));
            }
        }
        Ok(checks)
    }

    /// The landing's verdicts that the release of `component` takes. Where
    /// its commit names signed results they are what those of the
    /// component's checks say ([`Run::checks_of`]), each asked of the store
    /// by its hash, and the landing is asked for no verdict, so a result of
    /// another check stops nothing; where no landing up to it says anything
    /// of results, they are those that it recorded. A landing that says
    /// nothing of them after one that does is refused naming both, whatever
    /// it recorded, and so is an entry before the last of its push, since the
    /// last holds the work of the whole push.
    fn verdicts(&mut self, component: &Component) -> SeamResult<Read> {
        let checks = self.checks_of(component)?;
        if let Some(read) = self.named.get(&checks) {
            return read.clone();
        }
        let revision = self.landed.revision();
        let read = match self.seams.landing.results_of(revision, Some(&checks)) {
            Ok(LandedResults::Before) => return self.recorded(),
            Ok(LandedResults::Named(named)) => self.taken(named),
            Ok(LandedResults::OfOthers) => Ok(Read {
                names_results: true,
                ..Read::default()
            }),
            Ok(LandedResults::Silent { earlier }) => Err(results::silent(revision, earlier)),
            Ok(LandedResults::LaterEntry { later }) => {
                Err(results::before_the_last(revision, later))
            }
            Ok(LandedResults::Unread { why, .. }) | Err(why) => Err(why),
        };
        self.named.insert(checks, read.clone());
        read
    }

    /// The verdicts that the landing recorded, read once for the revision.
    fn recorded(&mut self) -> SeamResult<Read> {
        let (landing, revision) = (&self.seams.landing, self.landed.revision());
        let read = self.recorded.get_or_insert_with(|| {
            let recorded = landing.verdicts_of(revision)?;
            Ok(Read {
                verdicts: recorded.verdicts,
                unread: recorded.unread,
                lacking: recorded.lacking,
                ..Read::default()
            })
        });
        read.clone()
    }

    /// The verdict of each result of `named`, read from the store.
    fn taken(&self, named: Vec<LandedResult>) -> SeamResult<Read> {
        let roots = || self.history.roots(self.landed);
        let verdicts = results::verdicts(self.seams, &self.listed, self.landed, &named, roots)?;
        Ok(Read {
            verdicts,
            names_results: !named.is_empty(),
            named,
            ..Read::default()
        })
    }

    /// What the provenance of an output that `task` makes says its file came
    /// from: the check, and `from`, the result that the landing commit names
    /// for it and the file taken from that. None where the commit names no
    /// signed result of any check, so such a version is published as it was.
    fn made_by(read: &Read, task: Option<&BuildTask>, from: Option<FromResult>) -> Option<MadeBy> {
        if !read.names_results {
            return None;
        }
        Some(MadeBy {
            check: Check::new(task?.as_str()),
            from,
        })
    }

    /// The signed result of `read` that gives `entry`, the file taken for
    /// `built`; none where the landing recorded the verdict itself.
    fn from_result(built: &Built, entry: &CacheEntry, read: &Read) -> Option<FromResult> {
        let mut named = read.named.iter().zip(&read.verdicts);
        let (result, _) = named.find(|(_, verdict)| {
            (&verdict.build, &verdict.check) == (&built.build, &built.check)
                && verdict.files.contains(&entry.digest)
        })?;
        Some(FromResult {
            result: result.digest.clone(),
            file: entry.digest.clone(),
        })
    }

    /// The refusal of `component` for `output`, whose build has no entry rendered: where a
    /// signed result that the landing names gives the build's files and the
    /// store holds none of them, naming the check, the result and the first
    /// file, with the command that makes them again; where no pass names a file
    /// of the build, saying what names one ([`no_digest`]); and otherwise naming
    /// the output and the build, with why each pass that names files of it does
    /// not count, and the store only where a pass that counts had it asked
    /// ([`find`]).
    fn not_stored(
        &self,
        component: &ComponentName,
        output: &OutputTask,
        built: &Built,
        read: &Read,
    ) -> SeamError {
        let Built {
            build,
            check,
            naming,
        } = built;
        let from = read
            .named
            .iter()
            .zip(&read.verdicts)
            .find(|(_, v)| (&v.build, &v.check) == (build, check));
        if let Some((named, verdict)) = from {
            let store = find(self.seams, &self.listed, (build, check), naming);
            if matches!(store, Err(SeamError::Absent(_))) {
                let file = verdict.files.first().cloned();
                let at = (self.landed.branch(), self.landed.revision());
                return results::lost(self.seams.landing.as_ref(), at, named, file);
            }
        }
        let uncounted = self.listed.uncounted(self.seams, (build, check), naming);
        let trusted = trusted(self.seams, &self.listed, (build, check), naming);
        let names_one = trusted.is_ok_and(|digests| !digests.is_empty());
        if uncounted.is_empty() && !names_one {
            return no_digest(component, &output.output, built);
        }
        let not = SeamError::refused(
            &bound(Seam::Store),
            Why::NotInStore {
                output: output.output.clone(),
                build: build.clone(),
            },
            check::words_of(&uncounted),
        );
        match names_one {
            true => asked_of(not, &self.ask.store),
            false => not,
        }
    }

    /// The cache entry of `built` that the store holds, as [`find`] finds it,
    /// resolved once per publish
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks); none where the
    /// store does not name it, and any other answer of the store is the
    /// publish's whole answer. A build that two tasks name is refused where
    /// their passes give it other bytes, since a build is one task's. The store
    /// is asked only to resolve
    /// (only-a-publish-makes-an-artifact-of-a-cache-entry).
    fn entry(&mut self, built: &Built) -> SeamResult<Option<CacheEntry>> {
        let Built {
            build,
            check,
            naming,
        } = built;
        let (seams, listed) = (self.seams, &self.listed);
        let found = || match find(seams, listed, (build, check), naming) {
            Ok(digest) => Ok(Some(digest)),
            Err(SeamError::Absent(_)) => Ok(None),
            Err(not) => Err(not),
        };
        let (by, answer) = self
            .found
            .entry(build.clone())
            .or_insert_with(|| (check.clone(), found()));
        let answer = answer.clone()?;
        if by != check && found()? != answer {
            return Err(two_tasks(build, by, check));
        }
        Ok(answer.map(|digest| CacheEntry {
            build: build.clone(),
            digest,
        }))
    }

    /// Whether the build makes the outputs of a component whose verdicts are
    /// `read` here, and no entry of the store is taken for them: where there is
    /// no verdict, and the policy at the judging revision lists no signer of
    /// results. Where it lists one, nothing is built here, whatever the landing
    /// says or recorded, so an output with no result is refused
    /// (timber-carries-sluices-signed-results-into-its-store,
    /// a-publish-with-verdicts-asks-the-build-seam-for-nothing).
    fn made_here(&self, read: &Read) -> SeamResult<bool> {
        Ok(read.verdicts.is_empty() && !self.listed.asks_results()?)
    }

    /// Each of `outputs`, handed with its task, built where
    /// [`Run::made_here`] says so: every output ensured in one asking, then each
    /// reported, the first the build did not pass refusing the version
    /// (every-outputs-outcome-is-read-before-anything-is-offered).
    fn ensured(
        &self,
        outputs: Vec<(OutputTask, Ecosystem, &'a dyn Projection)>,
        read: &Read,
    ) -> SeamResult<Vec<Judged<'a>>> {
        let (build, revision) = (&self.seams.build, self.landed.revision());
        let handed: Vec<OutputTask> = outputs.iter().map(|(h, _, _)| h.clone()).collect();
        let ensured = build.ensure(revision, &handed);
        ensured.map_err(|not| read.asked_for(not))?;
        let mut judged = Vec::new();
        for (handed, ecosystem, projection) in outputs {
            let report = build.report(revision, &handed)?;
            judged.push(Judged {
                made_by: Self::made_by(read, handed.task.as_ref(), None),
                name: handed.output,
                report,
                ecosystem,
                projection,
                verdicts: Vec::new(),
            });
        }
        for output in &judged {
            passed(&output.name, &output.report)?;
        }
        Ok(judged)
    }

    /// Each of `outputs`, handed with its task, judged by the verdicts of
    /// `read` where [`Run::made_here`] says that none is built, with nothing
    /// built, rendered or restored: by the verdicts of its task, in declared order, the first
    /// that fails refusing the version; then by the cache entry of its build
    /// identity alone, the first output whose entry the store lacks refusing
    /// the version, its words saying why each pass that names files of that
    /// build does not count
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
    /// absent-refused-and-unreadable-are-three-answers).
    fn checked(
        &mut self,
        component: &ComponentName,
        outputs: Vec<(OutputTask, Ecosystem, &'a dyn Projection)>,
        read: &Read,
    ) -> SeamResult<Vec<Checked<'a>>> {
        let mut builds = Vec::new();
        for (handed, _, _) in &outputs {
            builds.push(self.by_task(handed, read)?);
        }
        let mut entries = Vec::new();
        for built in &builds {
            entries.push(self.entry(built)?);
        }
        let mut checked = Vec::new();
        for (((handed, ecosystem, projection), built), entry) in
            outputs.into_iter().zip(builds).zip(entries)
        {
            let Some(entry) = entry else {
                return Err(self.not_stored(component, &handed, &built, read));
            };
            let verdicts = self.listed.carried(self.seams, built.naming.clone())?;
            checked.push(Checked {
                handed,
                ecosystem,
                projection,
                built,
                entry,
                verdicts,
            });
        }
        Ok(checked)
    }

    /// Each of `outputs` restored, and the build asked to make nothing
    /// (a-publish-runs-no-build-tool,
    /// a-publish-with-verdicts-asks-the-build-seam-for-nothing): the cache
    /// entry of each one's build rendered at the ask's working tree, one that
    /// no projection renders refusing the version as one the store lacks does;
    /// then each output written by the build from its entry's own bytes, over
    /// what is there. Any other answer of a render or a restore is the whole
    /// answer. What a command of the repository writes after it is not
    /// checked, so the last restore comes after the last such command.
    fn restored(
        &self,
        component: &ComponentName,
        outputs: &[Checked<'a>],
        read: &Read,
    ) -> SeamResult<Vec<Judged<'a>>> {
        let mut rendered = BTreeSet::new();
        for output in outputs {
            if !rendered.insert(&output.entry.build) {
                continue;
            }
            match fill(self.seams, output.entry.clone(), &self.ask.tree) {
                Ok(_) => {}
                Err(SeamError::Absent(_)) => {
                    return Err(self.not_stored(component, &output.handed, &output.built, read));
                }
                Err(not) => return Err(not),
            }
        }
        let (build, revision) = (&self.seams.build, self.landed.revision());
        let restored = outputs.iter().map(|output| {
            Ok(Judged {
                name: output.handed.output.clone(),
                report: build.restore(revision, &output.handed, &output.entry)?,
                ecosystem: output.ecosystem.clone(),
                projection: output.projection,
                made_by: Self::made_by(
                    read,
                    output.handed.task.as_ref(),
                    Self::from_result(&output.built, &output.entry, read),
                ),
                verdicts: output.verdicts.clone(),
            })
        });
        restored.collect()
    }

    /// Where the landing carries the verdicts of `read`, `output` passes only by a passing
    /// verdict of its task, the check the declarations name for it, that counts
    /// by the policy at the judging revision ([`Listed::first_counted`]): the
    /// build identity the first of them names, in the landing's order, and every
    /// verdict naming that build, pass or not, counted or not, from which its
    /// provenance carries each that is the landing's own or stands for it
    /// ([`Listed::carried`])
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
    /// timber-signs-only-what-its-own-party-observed). Refused unchecked,
    /// naming the checks the verdicts are of, where it has no task or no
    /// verdict is of its task; refused not passed, naming the first failed
    /// verdict's build identity, where every verdict of its task failed; and
    /// refused saying why where no pass of its task counts, since a result that
    /// does not count chooses no build
    /// (a-claim-counts-only-through-a-signer-the-policy-names). Each refusal
    /// names the records of the landing's own that could not be read.
    fn by_task(&self, output: &OutputTask, read: &Read) -> SeamResult<Built> {
        let verdicts = &read.verdicts;
        let of_task: Vec<&Verdict> = match &output.task {
            Some(task) => verdicts
                .iter()
                .filter(|v| v.check.as_str() == task.as_str())
                .collect(),
            None => Vec::new(),
        };
        let Some(first) = of_task.first() else {
            let mut checks = Vec::new();
            for verdict in verdicts {
                if !checks.contains(&verdict.check) {
                    checks.push(verdict.check.clone());
                }
            }
            return Err(SeamError::refused(
                &bound(Seam::Landing),
                Why::Unchecked {
                    output: output.output.clone(),
                    task: output.task.clone(),
                    checks,
                },
                read.unread(),
            ));
        };
        let passes: Vec<&Verdict> = of_task
            .iter()
            .copied()
            .filter(|v| v.outcome == Outcome::Pass)
            .collect();
        if passes.is_empty() {
            return Err(SeamError::refused(
                &bound(Seam::Landing),
                Why::NotPassed {
                    output: output.output.clone(),
                    build: first.build.clone(),
                    outcome: Outcome::Fail,
                },
                read.unread(),
            ));
        }
        let Some(passing) = self.listed.first_counted(self.seams, &passes)? else {
            return Err(self.none_counts(output, &first.check, &passes, read));
        };
        Ok(Built {
            build: passing.build.clone(),
            check: first.check.clone(),
            naming: naming(verdicts, &passing.build),
        })
    }

    /// The refusal of a version whose `output` is made by the task `check`,
    /// none of whose `passes` counts: why each does not, with the lines that
    /// would name its signer in what the policy requires of a version too.
    fn none_counts(
        &self,
        output: &OutputTask,
        check: &Check,
        passes: &[&Verdict],
        read: &Read,
    ) -> SeamError {
        let required = policy_at(self.policy, self.judging, &Audience::Acceptance);
        let claims = required.map_or_else(|_| Vec::new(), |required| required.claims().to_vec());
        let asked = claims
            .iter()
            .find(|claim| claim.kind == ClaimKind::Verdict && claim.check.as_ref() == Some(check));
        let requirement = asked.map(|claim| Requirement {
            claim,
            table: ACCEPTANCE_TABLE,
        });
        let of_it = passes.iter().copied();
        let why = check::words_of(&self.listed.why_not(self.seams, of_it, requirement));
        let why: Vec<String> = why.into_iter().chain(read.unread()).collect();
        let none = format!(
            "{} is made by {check}, and no pass of it counts by the policy at {}",
            output.output,
            self.judging.revision()
        );
        SeamError::refused(
            &bound(Seam::Landing),
            Why::Said,
            Some(if why.is_empty() {
                none
            } else {
                format!("{none}: {}", why.join("; "))
            }),
        )
    }

    /// The publishing repository, by the owner and name of its landed
    /// branch's remote's address as the git configuration writes it,
    /// with no `insteadOf` applied
    /// (an-address-a-client-records-names-no-host-and-no-owner,
    /// one-serving-process-answers-a-host); none where the branch names no
    /// remote or its address gives no owner and name, as a local path
    /// does, and the publish goes on
    /// (the-version-is-derived-and-claimed-before-anything-is-packed,
    /// every-claim-names-its-revision-and-its-build,
    /// an-artifacts-name-points-at-its-versions-index). A configuration
    /// that cannot be read is the answer.
    fn repository(&mut self) -> SeamResult<Option<RepositoryName>> {
        let (history, branch) = (self.history, self.landed.branch());
        self.repository
            .get_or_insert_with(|| {
                let Some(remote) = history.remote(branch)? else {
                    return Ok(None);
                };
                Ok(history
                    .remote_url(&remote)?
                    .as_deref()
                    .and_then(RepositoryName::from_remote))
            })
            .clone()
    }

    /// The digest of the policy file that this publish read its declarations
    /// from, the judging revision's, by the read that a check of a move holds
    /// each provenance to, and read once
    /// (each-check-of-a-move-works-out-the-acceptance).
    fn judged_by(&self) -> SeamResult<Digest> {
        self.judged_by
            .get_or_init(|| Ok(self.policy.signed_over(self.judging.revision())?.policy))
            .clone()
    }

    /// The layout line the repository's file writes at the judging
    /// revision (the-policy-is-read-from-a-landed-revision), signed as the
    /// party running the publish about `index`,
    /// naming the landed revision and no build identity, and attached to it
    /// (timber-signs-only-what-its-own-party-observed,
    /// every-claim-names-its-revision-and-its-build,
    /// a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
    /// an-attestation-is-kept-only-beside-its-digest). The given, which a
    /// file with no layout line answers, and a revision with no policy
    /// file attach nothing: a consumer lays the given beneath itself. A
    /// policy that cannot be read stops the publish before the name
    /// moves. An index already carrying a layout-policy claim that requires
    /// the same claims has nothing signed.
    fn layout_policy(&mut self, index: &Digest, component: &ComponentName) -> SeamResult<()> {
        let (seams, landed, judging) = (self.seams, self.landed, self.judging);
        let policy = self.policy;
        let required = self
            .layout
            .get_or_insert_with(|| policy_at(policy, judging, &Audience::Layout))
            .clone();
        let required = match required {
            Ok(Required::Layout { given: true, .. }) | Err(SeamError::Absent(_)) => return Ok(()),
            Ok(required) => required,
            Err(not) => return Err(not),
        };
        let body = layout_policy_body(required.claims());
        for envelope in seams.store.claims_of(index)? {
            let carried = Claim::on(&envelope, index).is_some_and(|c| {
                c.subject == *index
                    && layout_policy_claims(&c).is_some_and(|claims| claims == required.claims())
            });
            if carried && names::is_for(&envelope, &self.read_for(component))? {
                return Ok(());
            }
        }
        let claim = Claim {
            subject: index.clone(),
            kind: ClaimKind::LayoutPolicy,
            revision: landed.revision().clone(),
            build: None,
            body,
        };
        let envelope = self.sign(claim, component)?;
        seams.store.attach(index, &envelope)?;
        Ok(())
    }

    /// What a claim about a version of `component` is read for.
    fn read_for<'r>(&'r self, component: &'r ComponentName) -> names::ReadFor<'r> {
        names::ReadFor {
            repository: &self.own,
            component: Some(component),
        }
    }

    /// `claim`, about a version of `component`, signed as the party running
    /// the publish, for this repository on the landed branch.
    fn sign(&self, claim: Claim, component: &ComponentName) -> SeamResult<Envelope> {
        let origin = Origin {
            address: self.own.present()?.cloned(),
            branch: Some(self.landed.branch().clone()),
        };
        names::sign(
            self.seams,
            claim,
            &origin,
            Some(component),
            &self.ask.signer,
        )
    }

    /// The publish's link to its landing, about `index`, made for
    /// `revision`, the revision the version was claimed at, and naming the
    /// digest of each verdict of `read`, those that it takes for the landed
    /// revision, every one of this repository in its order, none where there is
    /// none; and
    /// its answer (every-publish-signs-a-link-to-its-landing,
    /// every-claim-names-its-revision-and-its-build). A link the index
    /// carries already, of the ask's signer alone and the same body, is
    /// the link, and nothing is signed: a second of the same says nothing
    /// new. Otherwise the first bound signer signs it as the party running
    /// the publish, and it is attached beside the index
    /// (timber-signs-only-what-its-own-party-observed,
    /// an-attestation-is-kept-only-beside-its-digest). A link that cannot
    /// be signed or attached stops the version before any name is made.
    fn link(
        &self,
        index: &Digest,
        component: &ComponentName,
        revision: &Revision,
        read: &Read,
    ) -> SeamResult<(Envelope, Attached)> {
        let mut verdicts = Vec::new();
        for verdict in &read.verdicts {
            if self.listed.misnamed(verdict)?.is_none() {
                verdicts.push(verdict.envelope.digest());
            }
        }
        let link = Link {
            index: index.clone(),
            revision: revision.clone(),
            verdicts,
        };
        let seams = self.seams;
        let attached = |envelope: Digest| Attached {
            kind: ClaimKind::Link,
            signer: self.ask.signer.clone(),
            envelope,
            on: index.clone(),
        };
        for envelope in seams.store.claims_of(index)? {
            let carried = envelope.sole().is_some_and(|s| s.signer == self.ask.signer)
                && Claim::from_envelope(&envelope).and_then(|c| Link::of(&c)) == Some(link.clone());
            if carried && names::is_for(&envelope, &self.read_for(component))? {
                let digest = envelope.digest();
                return Ok((envelope, attached(digest)));
            }
        }
        let envelope = self.sign(link.claim(), component)?;
        let put = seams.store.attach(index, &envelope)?;
        Ok((envelope, attached(put.digest)))
    }

    /// Whether the store can hold `name`, a version's. A bolt's holds the bolt's
    /// whole name, never a part of it
    /// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c),
    /// so the refusal of one says what a person does.
    fn takes(&self, name: &Name) -> SeamResult<()> {
        self.seams
            .store
            .takes_name(name)
            .map_err(|not| match self.of {
                VersionsOf::Default => not,
                VersionsOf::Bolt(_) => {
                    let bolt = self.landed.branch();
                    let words = format!(
                        "The version holds the name of {bolt}: land its work on a bolt with a \
                     shorter name"
                    );
                    with_words(not, words)
                }
            })
    }

    fn component(&mut self, versioned: &Versioned) -> SeamResult<Published> {
        let component = self.component_of(&versioned.component);
        let seams = self.seams;

        // The version's name, before the build is asked, so a version that the
        // store cannot hold claims no tag.
        let name = version_name(&component.name, &versioned.name);
        self.takes(&name)?;

        // Every output's projection, before the build is asked.
        let mut projections = Vec::new();
        for output in &component.outputs {
            let ecosystem = self
                .declared
                .projection_of(&component.name, output)
                .ok_or_else(|| {
                    SeamError::refused(
                        &Source::history(LOCAL),
                        Why::NoProjection {
                            component: component.name.clone(),
                            output: output.clone(),
                        },
                        None,
                    )
                })?;
            let projection = seams.projection(ecosystem).ok_or_else(|| {
                SeamError::absent(&bound(Seam::Host), format!("projection for {ecosystem}"))
            })?;
            projections.push((ecosystem.clone(), projection));
        }

        // Each output handed with the build task the declarations name for
        // it (`the-policy-seam-answers-the-repositorys-declarations`), then
        // every one taken from the store or every one built here, as
        // `made_here` says. Each one taken is judged before any is restored.
        // A component that declares no outputs asks the build nothing and
        // renders no entry
        // (a-publish-runs-no-build-tool,
        // a-host-pushes-only-the-cache-entries-of-its-own-tasks).
        let handed: Vec<(OutputTask, Ecosystem, &'a dyn Projection)> = component
            .outputs
            .iter()
            .zip(projections)
            .map(|(output, (ecosystem, projection))| {
                (self.declared.task_of(output), ecosystem, projection)
            })
            .collect();
        //
        // The verdicts are read for a component with no output too, since the
        // link names each, so nothing is claimed where one cannot be had.
        let read = self.verdicts(component)?;
        let (mut outputs, checked) = if !handed.is_empty() && self.made_here(&read)? {
            (self.ensured(handed, &read)?, Vec::new())
        } else {
            (Vec::new(), self.checked(&component.name, handed, &read)?)
        };
        // Restored here for its answer alone, so one that cannot be restored
        // claims no name.
        self.restored(&component.name, &checked, &read)?;

        // The publishing repository, read before anything is claimed or
        // packed, so a configuration that cannot be read offers
        // nothing.
        let repository = self.repository()?;
        // And the address that each claim names, for the same reason.
        self.own.present()?;
        // And the policy file that each provenance names.
        self.judged_by()?;

        // The name claimed after judging and before any pack
        // (the-version-is-derived-and-claimed-before-anything-is-packed),
        // then the version's notes rendered from the commits it is
        // derived from, so nothing of them exists before the claim
        // (a-versions-notes-are-rendered-by-the-version-rules-tool).
        let claimed = claim(self.history, self.landed, versioned)?;
        let rendered = notes::render(
            self.history,
            &component.name,
            &versioned.version,
            &versioned.name,
            &claimed.revision,
            &noted_of(versioned),
        )?;

        // A name already held makes this a repeat; so does a declared
        // component's bare tag, as a publish before version names carried
        // their component named it, which this one names the new way at
        // the same index.
        let (held, unnamed) = match self.seams.store.resolve(&name) {
            Ok(index) => (Some(self.held(&index)?), false),
            Err(SeamError::Absent(_)) if component.name.as_str() != REPOSITORY => {
                let bare = version_name(&ComponentName::new(REPOSITORY), &versioned.name);
                match self.seams.store.resolve(&bare) {
                    Ok(index) => (Some(self.held(&index)?), true),
                    Err(SeamError::Absent(_)) => (None, false),
                    Err(not) => return Err(not),
                }
            }
            Err(SeamError::Absent(_)) => (None, false),
            Err(not) => return Err(not),
        };

        // Each checked output restored again, since the template of the notes
        // can run a command of the repository, and git its hooks. From here to
        // the last pack nothing of the repository runs, so what is packed is
        // the bytes that the checks passed
        // (each-file-is-built-once-and-taken-everywhere-by-its-digest).
        outputs.extend(self.restored(&component.name, &checked, &read)?);

        // Each output packed at its build identity with the version, its
        // component, the component's outputs as the build left them and
        // its paths' match, the version rule's own, and a pack that names
        // no metadata refused before anything is offered
        // (a-version-belongs-to-a-declared-component,
        // every-outputs-outcome-is-read-before-anything-is-offered).
        let built: Vec<Output> = outputs
            .iter()
            .map(|output| Output {
                name: output.name.clone(),
                files: output.report.files.clone(),
            })
            .collect();
        let holds = paths_hold(&component.paths)?;
        let at = PackAt {
            version: &versioned.version,
            component,
            outputs: &built,
            holds: &holds,
        };
        let mut packed = Vec::new();
        for (output, files) in outputs.iter().zip(&built) {
            let answer = output
                .projection
                .pack(files, &output.report.build, Some(&at))?;
            let Some(meta) = answer.meta else {
                return Err(SeamError::refused(
                    &Source::new(Seam::Projection, output.ecosystem.as_str()),
                    Why::Said,
                    Some(format!(
                        "{} was packed at {} and the answer names no metadata",
                        output.name, versioned.version
                    )),
                ));
            };
            packed.push(PackedArtifact {
                bytes: answer.bytes,
                meta,
                same_again: answer.same_again,
            });
        }

        let (artifacts, (notes, answered)) = match held {
            Some((index, meta, artifacts)) => {
                let (artifacts, notes) = self.again(
                    versioned,
                    &claimed.revision,
                    &outputs,
                    &packed,
                    &rendered,
                    &artifacts,
                )?;
                self.layout_policy(&index, &component.name)?;
                let link = self.link(&index, &component.name, &claimed.revision, &read)?;
                self.name_artifacts(&index, &packed)?;
                if unnamed {
                    self.seams.store.name(&name, &index, None)?;
                }
                return self.record(
                    versioned,
                    component,
                    &claimed.revision,
                    index,
                    link,
                    VersionOutput::all_of(&meta),
                    artifacts,
                    notes,
                    named_in(&meta),
                );
            }
            None => self.offer(versioned, &outputs, &packed, &rendered, &claimed.revision)?,
        };

        // What caused the version, read once everything it holds is
        // offered, so a mark is made only where an index follows
        // (each-version-carries-the-path-of-what-caused-it).
        let (caused, mut said) = self.caused(component, &versioned.version)?;

        // The index last, naming the notes after the outputs' artifacts,
        // then the version's name moved from nothing to it
        // (every-outputs-outcome-is-read-before-anything-is-offered,
        // a-versions-notes-are-rendered-by-the-version-rules-tool,
        // a-name-moves-only-from-the-digest-it-is-expected-at).
        let meta = IndexMeta::new(
            component.name.clone(),
            versioned.version.clone(),
            artifacts
                .iter()
                .map(|(artifact, _)| artifact.clone())
                .chain(std::iter::once(notes))
                .collect(),
        )
        .map_err(|bad| {
            SeamError::refused(&bound(Seam::Projection), Why::Said, Some(bad.to_string()))
        })?
        .published_from(claimed.revision.clone(), repository)
        .caused(caused)
        .says_breaking(Some(versioned.breaking()));
        said.causes = meta.causes().to_vec();
        let outputs = VersionOutput::all_of(&meta);
        let index = self
            .seams
            .store
            .put_artifact(&Manifest::Index(meta))?
            .digest;
        self.layout_policy(&index, &component.name)?;
        let link = self.link(&index, &component.name, &claimed.revision, &read)?;
        self.name_artifacts(&index, &packed)?;
        self.seams.store.name(&name, &index, None)?;
        let artifacts = artifacts.into_iter().map(|(_, a)| a).collect();
        self.record(
            versioned,
            component,
            &claimed.revision,
            index,
            link,
            outputs,
            artifacts,
            Some(answered),
            said,
        )
    }

    /// What the index of `component`'s new version says of its causes, and
    /// what the publish says of them beside it
    /// (each-version-carries-the-path-of-what-caused-it): its mark, made
    /// now where the shared history holds none, and the index of its last
    /// version; then, of each commit since that changed its paths, a bump
    /// where the commit's tree is the one its trailers name, bringing what
    /// each version it took brought, and a change of the version's own
    /// otherwise. A commit that adds to its bump is both. A version taken
    /// whose causes are not all known is a change of its own too, and so
    /// is the component's first version. A mark or a commit that cannot be
    /// read stops the component before its index is put.
    fn caused(&mut self, component: &Component, version: &Version) -> SeamResult<(Caused, Said)> {
        let fresh = mark_of(&self.ask.fresh_mark, &component.name);
        let mark = self.history.mark(self.landed, &component.name, &fresh)?;
        let last = last_version(self.seams, self.history, self.landed, self.of, component)?;

        let mut said = Said::default();
        let mut own = last.is_none();
        let mut brought = Vec::new();
        let changes = match &last {
            Some(last) => {
                self.history
                    .changes_since(self.landed, &last.tag.revision, &component.paths)?
            }
            None => Vec::new(),
        };
        for change in changes {
            let bump = Bump::of_message(&change.commit.message);
            if bump.as_ref().is_none_or(|bump| bump.tree != change.tree) {
                own = true;
                said.unmerged.extend(change.unmerged.map(|why| Unmerged {
                    revision: change.commit.revision,
                    why,
                }));
            }
            for takes in bump.into_iter().flat_map(|bump| bump.takes) {
                if said.takes.iter().any(|taken| taken.takes == takes) {
                    continue;
                }
                let unread = match self.takers.brought(&takes) {
                    Ok(theirs) => {
                        brought.push(theirs);
                        None
                    }
                    Err(not) => {
                        own = true;
                        Some(not)
                    }
                };
                said.takes.push(Taken { takes, unread });
            }
        }

        let (causes, private) = match combine(version, own, &brought, &mark, &self.ask.visibility) {
            Ok(named) => named,
            Err(unsaid) => {
                said.unsaid = Some(unsaid);
                Default::default()
            }
        };
        said.own = Some(own || causes.iter().any(|c| c.key() == (&mark, version)));
        let caused = Caused {
            mark: Some(mark),
            previous: last.map(|last| last.index),
            causes,
            private,
        };
        Ok((caused, said))
    }

    /// Each packed artifact named `artifact/<ecosystem>/<name>@<version>` at
    /// `index` (an-artifacts-name-points-at-its-versions-index). Every name is
    /// resolved before any is made: one at this index is left as it is, one at
    /// another digest refuses the version naming the name, the digest it is at
    /// and this index, and nothing is made; then each absent one is made from
    /// nothing, a refusal from the store answered as it gave it and never
    /// asked again
    /// (a-store-profile-declares-whether-its-names-take-a-condition,
    /// every-act-resolves-a-name-to-a-digest-first,
    /// a-name-moves-only-from-the-digest-it-is-expected-at).
    fn name_artifacts(&self, index: &Digest, packed: &[PackedArtifact]) -> SeamResult<()> {
        let store = &self.seams.store;
        let mut absent = Vec::new();
        for packed in packed {
            let meta = &packed.meta;
            let name = artifact_name(meta.ecosystem(), meta.name(), meta.version());
            match store.resolve(&name) {
                Ok(at) if at == *index => {}
                Ok(other) => {
                    return Err(SeamError::refused(
                        &self.ask.store,
                        Why::NameAt {
                            at: Some(other.clone()),
                        },
                        Some(format!(
                            "{name} names {other}, and this publish's index is {index}"
                        )),
                    ))
                }
                Err(SeamError::Absent(_)) => absent.push(name),
                Err(not) => return Err(not),
            }
        }
        for name in absent {
            store.name(&name, index, None)?;
        }
        Ok(())
    }

    /// The index a held name names, what it says and each artifact it
    /// names, with the digests of its bytes, as the store holds them.
    fn held(&self, index: &Digest) -> SeamResult<HeldIndex> {
        let not_a = |what: &str, digest: &Digest| {
            SeamError::unreadable(
                &self.ask.store,
                format!("{digest} as {what}"),
                Some(format!("{digest} holds no {what}")),
            )
        };
        let Held::Manifest(Manifest::Index(meta)) = self.seams.store.read(index)? else {
            return Err(not_a("an index", index));
        };
        let mut artifacts = Vec::new();
        for artifact in meta.artifacts() {
            let Held::Manifest(Manifest::Artifact { layers, .. }) =
                self.seams.store.read(&artifact.digest)?
            else {
                return Err(not_a("an artifact", &artifact.digest));
            };
            artifacts.push((artifact.clone(), layers));
        }
        Ok((index.clone(), meta, artifacts))
    }

    /// A repeat publish's packs, and the notes rendered again, compared
    /// with what the index holds, before anything is put; all the same,
    /// the artifacts as the index names them with the claims this host
    /// attached to them, read and not signed again but where none counts for
    /// this repository and the component ([`Run::records`]). None are added to an
    /// index that names no notes
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
    fn again(
        &self,
        versioned: &Versioned,
        revision: &Revision,
        outputs: &[Judged],
        packed: &[PackedArtifact],
        rendered: &Rendered,
        held: &[(Artifact, Vec<Digest>)],
    ) -> SeamResult<(Vec<PublishedArtifact>, Option<PublishedNotes>)> {
        let mut same = Vec::new();
        for (output, packed) in outputs.iter().zip(packed) {
            let now = Digest::of(&packed.bytes);
            let found = held.iter().find(|(a, _)| {
                a.meta.ecosystem() == packed.meta.ecosystem() && a.meta.name() == packed.meta.name()
            });
            let differed = |first: Option<Digest>| {
                SeamError::refused(
                    &bound(Seam::Projection),
                    Why::Differed {
                        artifact: packed.meta.clone(),
                        first,
                        now: now.clone(),
                    },
                    None,
                )
            };
            let Some((artifact, layers)) = found else {
                return Err(differed(None));
            };
            if *layers != [now.clone()] || artifact.meta != packed.meta {
                return Err(differed(layers.first().cloned()));
            }
            same.push((output, packed, artifact.digest.clone(), now));
        }

        let meta = notes_meta(versioned)?;
        let now = Digest::of(rendered.bytes());
        let found = held.iter().find(|(a, _)| {
            a.meta.ecosystem().as_str() == NOTES && a.meta.name().as_str() == meta.name().as_str()
        });
        let notes = match found {
            None => None,
            Some((artifact, layers)) if *layers == [now.clone()] && artifact.meta == meta => {
                Some(artifact.digest.clone())
            }
            Some((_, layers)) => {
                return Err(SeamError::refused(
                    &Source::history(LOCAL),
                    Why::Differed {
                        artifact: meta,
                        first: layers.first().cloned(),
                        now,
                    },
                    None,
                ))
            }
        };

        let mut artifacts = Vec::new();
        for (output, packed, digest, bytes) in same {
            let claims = self.records(&versioned.component, &digest, || {
                self.record_of(versioned, output, &packed.meta, &digest, revision)
            })?;
            artifacts.push(answered(output, packed, digest, bytes, claims));
        }
        let notes = match notes {
            Some(digest) => Some(PublishedNotes {
                claims: self.records(&versioned.component, &digest, || {
                    self.notes_record(versioned, &digest, revision)
                })?,
                digest,
                bytes: now,
                text: rendered.text.clone(),
            }),
            None => None,
        };
        Ok((artifacts, notes))
    }

    /// The provenance claims this host attached to `digest`, an artifact of a
    /// version of `component`, as the store holds them, each
    /// that counts for this repository and the component. Where none does and
    /// no other host's does in their place, as for a version published with no
    /// address, `sign` makes one beside those there.
    fn records(
        &self,
        component: &ComponentName,
        digest: &Digest,
        sign: impl FnOnce() -> SeamResult<Attached>,
    ) -> SeamResult<Vec<Attached>> {
        let mut claims = Vec::new();
        let (mut signed, mut by_another) = (false, false);
        for envelope in self.seams.store.claims_of(digest)? {
            let is_record = Claim::on(&envelope, digest)
                .is_some_and(|c| c.kind == ClaimKind::Provenance && c.subject == *digest);
            if !is_record {
                continue;
            }
            let ours = envelope.sole().is_some_and(|s| s.signer == self.ask.signer);
            let counts = names::is_for(&envelope, &self.read_for(component))?;
            signed |= ours;
            by_another |= counts && !ours;
            if ours && counts {
                claims.push(Attached {
                    kind: ClaimKind::Provenance,
                    signer: self.ask.signer.clone(),
                    envelope: envelope.digest(),
                    on: digest.clone(),
                });
            }
        }
        if claims.is_empty() && (signed || !by_another) {
            claims.push(sign()?);
        }
        Ok(claims)
    }

    /// `claim`, a build record of the version of `component`, signed and
    /// attached beside what it is about.
    fn attached(&self, claim: Claim, component: &ComponentName) -> SeamResult<Attached> {
        let on = claim.subject.clone();
        let envelope = self.sign(claim, component)?;
        let attached = self.seams.store.attach(&on, &envelope)?;
        Ok(Attached {
            kind: ClaimKind::Provenance,
            signer: self.ask.signer.clone(),
            envelope: attached.digest,
            on,
        })
    }

    /// The provenance of `output`, packed as the artifact `digest` that `meta`
    /// says.
    fn record_of(
        &self,
        versioned: &Versioned,
        output: &Judged,
        meta: &ArtifactMeta,
        digest: &Digest,
        revision: &Revision,
    ) -> SeamResult<Attached> {
        let provenance = Provenance {
            output: output.name.clone(),
            ecosystem: meta.ecosystem().clone(),
            name: meta.name().clone(),
            version: versioned.version.clone(),
            outcome: output.report.outcome,
            made_by: output.made_by.clone(),
            executor: Some(Executor::open(&self.ask.signer)),
            carried: output
                .verdicts
                .iter()
                .map(|v| Carried::from_landing(v, self.landed.revision()))
                .collect(),
        };
        let claim = provenance.claim(
            digest.clone(),
            revision.clone(),
            output.report.build.clone(),
        );
        self.attached(
            provenance::judged_by(claim, &self.judged_by()?),
            &versioned.component,
        )
    }

    /// The notes' claim, the publisher's own, naming the revision and
    /// the commits they were rendered from and no build, since no
    /// build made them
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool,
    /// timber-signs-only-what-its-own-party-observed,
    /// every-claim-names-its-revision-and-its-build).
    fn notes_record(
        &self,
        versioned: &Versioned,
        notes: &Digest,
        revision: &Revision,
    ) -> SeamResult<Attached> {
        let claim = notes_said(versioned, &self.ask.signer).claim(notes.clone(), revision.clone());
        self.attached(
            provenance::judged_by(claim, &self.judged_by()?),
            &versioned.component,
        )
    }

    /// `bytes` put and checked against their own digest, then an artifact
    /// of `meta` naming them as its one layer
    /// (bytes-are-written-only-under-their-own-digest); the artifact's
    /// digest and the bytes'.
    fn put(&self, bytes: &[u8], meta: &ArtifactMeta) -> SeamResult<(Digest, Digest)> {
        let store = &self.seams.store;
        let expected = Digest::of(bytes);
        let answered = store.put_bytes(bytes)?.digest;
        if answered != expected {
            return Err(SeamError::refused(
                &self.ask.store,
                Why::OtherBytes { expected, answered },
                None,
            ));
        }
        let digest = store
            .put_artifact(&Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![expected.clone()],
            })?
            .digest;
        Ok((digest, expected))
    }

    /// A first publish's offer: each output's bytes and artifact put,
    /// then the notes', each checked against their own digest
    /// (bytes-are-written-only-under-their-own-digest), then each
    /// output's provenance signed and attached beside its artifact
    /// (an-attestation-is-kept-only-beside-its-digest,
    /// timber-signs-only-what-its-own-party-observed,
    /// every-claim-names-its-revision-and-its-build), and the notes'
    /// claim last
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
    fn offer(
        &self,
        versioned: &Versioned,
        outputs: &[Judged],
        packed: &[PackedArtifact],
        rendered: &Rendered,
        revision: &Revision,
    ) -> SeamResult<Offered> {
        let mut put = Vec::new();
        for packed in packed {
            put.push(self.put(&packed.bytes, &packed.meta)?);
        }
        let meta = notes_meta(versioned)?;
        let (notes, notes_bytes) = self.put(rendered.bytes(), &meta)?;

        let mut artifacts = Vec::new();
        for ((output, packed), (digest, bytes)) in outputs.iter().zip(packed).zip(put) {
            let claims =
                vec![self.record_of(versioned, output, &packed.meta, &digest, revision)?];
            artifacts.push((
                Artifact {
                    digest: digest.clone(),
                    meta: packed.meta.clone(),
                },
                answered(output, packed, digest, bytes, claims),
            ));
        }

        let claims = vec![self.notes_record(versioned, &notes, revision)?];
        Ok((
            artifacts,
            (
                Artifact {
                    digest: notes.clone(),
                    meta,
                },
                PublishedNotes {
                    digest: notes,
                    bytes: notes_bytes,
                    text: rendered.text.clone(),
                    claims,
                },
            ),
        ))
    }

    /// The publish recorded through the drive store, the last write, then the
    /// answer, each naming the store as the host's bindings name it
    /// (the-host-binds-its-seams-in-one-file); the record names each output
    /// as the index does, carries the notes' text and names their commits and
    /// their artifact exactly when the index names notes, and carries the
    /// link whole, the envelope attached beside the index
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool,
    /// timber-signs-only-what-its-own-party-observed,
    /// timbers-records-are-events-of-its-store-for-each-drive,
    /// every-publish-signs-a-link-to-its-landing). Where the drive store
    /// cannot be read, the answer says that the version is out, and the
    /// command that records it ([`Run::unrecorded`]).
    #[allow(clippy::too_many_arguments)]
    fn record(
        &self,
        versioned: &Versioned,
        component: &Component,
        revision: &Revision,
        index: Digest,
        (envelope, link): (Envelope, Attached),
        outputs: Vec<VersionOutput>,
        artifacts: Vec<PublishedArtifact>,
        notes: Option<PublishedNotes>,
        caused: Said,
    ) -> SeamResult<Published> {
        let store = self.ask.store.clone();
        self.seams
            .drive_store
            .record(&Record::Publish(timber_seams::Publish {
                component: component.name.clone(),
                version: versioned.version.clone(),
                tag: versioned.name.clone(),
                revision: revision.clone(),
                branch: self.ask.branch.clone(),
                index: index.clone(),
                store: store.clone(),
                outputs,
                notes: notes.as_ref().map(|notes| {
                    VersionNotes {
                        from: noted_of(versioned),
                        text: notes.text.clone(),
                        cut: false,
                        digest: notes.digest.clone(),
                    }
                    .kept()
                }),
                link: Some(envelope),
            }))
            .map_err(|not| self.unrecorded(versioned, revision, not))?;
        heads::after(self.seams);
        Ok(Published::Version {
            component: component.name.clone(),
            version: versioned.version.clone(),
            tag: versioned.name.clone(),
            revision: revision.clone(),
            branch: self.ask.branch.clone(),
            index,
            link,
            artifacts,
            notes,
            store,
            caused,
        })
    }

    /// `not`, the drive store's answer to the record of `versioned`, whose
    /// name is made by then: one that could not be read says beside its
    /// source's words that the version is published, that its record is not
    /// kept, and the one command that records it, a publish of the same
    /// `revision` again, which ends at the same index.
    fn unrecorded(&self, versioned: &Versioned, revision: &Revision, not: SeamError) -> SeamError {
        let SeamError::Unreadable(mut unread) = not else {
            return not;
        };
        let (component, version) = (&versioned.component, &versioned.version);
        let drive = self
            .ask
            .drive
            .as_ref()
            .map_or_else(String::new, |drive| format!(" --drive {drive}"));
        unread.what = format!(
            "{}: {component} {version} is published, its record is not kept, and \
             `timber publish {revision} --branch {} --component {component}{drive}` records it",
            unread.what, self.ask.branch
        );
        SeamError::Unreadable(unread)
    }
}

/// An index held already: its digest, what it says, and each artifact it
/// names with the digests of its bytes.
type HeldIndex = (Digest, IndexMeta, Vec<(Artifact, Vec<Digest>)>);

/// What a publish says of the causes of a version whose index is held
/// already: those it names, and no commit or version taken read for them.
fn named_in(index: &IndexMeta) -> Said {
    let causes = index.causes().to_vec();
    let own = index.mark().filter(|_| !causes.is_empty()).map(|mark| {
        causes
            .iter()
            .any(|cause| cause.key() == (mark, index.version()))
    });
    Said {
        causes,
        own,
        ..Said::default()
    }
}

/// The mark made for `component` where it has none, out of the publish's
/// one set of random digits: two components published at once get two, and
/// neither says its component's name, since the digits are written nowhere
/// (each-version-carries-the-path-of-what-caused-it).
fn mark_of(fresh: &Mark, component: &ComponentName) -> Mark {
    let digest = Digest::of(format!("{fresh} {component}").as_bytes()).to_string();
    let digits = digest.trim_start_matches("sha256:");
    Mark::parse(&digits[..32]).expect("a digest is written in hexadecimal digits")
}

/// What a first publish offered: each output's artifact with its
/// answer, and the notes' artifact with theirs.
type Offered = (
    Vec<(Artifact, PublishedArtifact)>,
    (Artifact, PublishedNotes),
);

/// Every one of `verdicts` that names `build`.
fn naming(verdicts: &[Verdict], build: &BuildId) -> Vec<Verdict> {
    verdicts
        .iter()
        .filter(|v| v.build == *build)
        .cloned()
        .collect()
}

/// The notes' metadata: the ecosystem reserved for them, named by the
/// component, at the version.
fn notes_meta(versioned: &Versioned) -> SeamResult<ArtifactMeta> {
    ArtifactMeta::new(
        Ecosystem::new(NOTES),
        EcosystemName::new(versioned.component.as_str()),
        versioned.version.clone(),
    )
    .map_err(|bad| SeamError::refused(&bound(Seam::Projection), Why::Said, Some(bad.to_string())))
}

/// What the notes' provenance says: the component, the version, the last
/// release tag and every commit the notes were rendered from, by its full
/// revision; and the executor that made the claim, `signer`'s, as each
/// output's provenance states it
/// (a-channels-policy-says-which-executors-it-trusts).
fn notes_said(versioned: &Versioned, signer: &SignerId) -> Notes {
    Notes {
        component: versioned.component.clone(),
        version: versioned.version.clone(),
        last: versioned.last.as_ref().map(|t| t.name.clone()),
        commits: versioned.since.iter().map(|c| c.revision.clone()).collect(),
        executor: Some(Executor::open(signer)),
    }
}

fn answered(
    output: &Judged,
    packed: &PackedArtifact,
    digest: Digest,
    bytes: Digest,
    claims: Vec<Attached>,
) -> PublishedArtifact {
    let meta: &ArtifactMeta = &packed.meta;
    PublishedArtifact {
        digest,
        bytes,
        ecosystem: meta.ecosystem().clone(),
        name: meta.name().clone(),
        store_name: artifact_name(meta.ecosystem(), meta.name(), meta.version()),
        output: output.name.clone(),
        build: output.report.build.clone(),
        same_again: packed.same_again,
        claims,
    }
}

/// Where the landing carries no verdicts, an output passes only by the
/// build's pass (every-outputs-outcome-is-read-before-anything-is-offered).
fn passed(output: &OutputName, report: &Report) -> SeamResult<()> {
    if report.outcome == Outcome::Pass {
        return Ok(());
    }
    Err(SeamError::refused(
        &bound(Seam::Build),
        Why::NotPassed {
            output: output.clone(),
            build: report.build.clone(),
            outcome: report.outcome,
        },
        None,
    ))
}
