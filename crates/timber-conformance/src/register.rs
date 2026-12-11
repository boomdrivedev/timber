//! The register: each of the statement's clauses on timber and on its
//! seams that no scenario cites yet, with the unit of the plan that will
//! cite it and why it waits
//! (every-profile-passes-the-one-conformance-suite,
//! the-suites-register-names-each-uncited-clause-as-pending). Every run
//! of the coverage check prints each as pending. An entry leaves the
//! register in the commit whose scenario first cites its clause, and the
//! check fails a clause both cited and registered.
//!
//! One entry per line, grouped by unit in the plan's order, so the units
//! of one bolt each remove a block of their own. A unit is a note for a
//! reader, named by its bolt and what it builds; the check reads it as
//! text, never as a reference.
//!
//! Beside them, the parts: each part of a clause a scenario cites whose
//! behaviour a later unit builds, with the part in a few words, the unit
//! that will build it and why it waits. The check prints each as pending
//! on every run, and fails a part of a clause no scenario cites, which
//! waits whole and belongs among the clauses.

/// A clause that waits: the unit that will cite it, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pending {
    pub clause: u16,
    pub unit: &'static str,
    pub why: &'static str,
}

const DRIVER: &str = "bolt 5 · the driver and the pool run publish";
const CATALOGUED: &str = "every-claim-takes-the-catalogued-kind-that-carries-it";
const PASSKEY: &str = "a-members-passkey-yes-is-the-channels-move";
const REBUILD: &str = "phase 2 · the verifier's rebuild";
const PHASE_2: &str = "phase 2";
const NO_GATE: &str = "a-channel-move-is-signed-by-whoever-makes-it";

// One entry per line, as the module says, wider than the formatter's
// width.
#[rustfmt::skip]
pub const PENDING: &[Pending] = &[
    Pending { clause: 135, unit: DRIVER, why: "A check job pushes what its run left before the landing and a publish takes its outputs from the store, and no publish reads the store for them yet." },
    Pending { clause: 139, unit: DRIVER, why: "The build answers what a checkout's run left, and the build seam has no such operation yet." },
    Pending { clause: 141, unit: CATALOGUED, why: "Every claim still takes a predicate type of timber's own, and a provenance, an acceptance, a rebuild, a test and a publish's link take the kinds SLSA and in-toto catalogue, the link in-toto's Link, only once the signer seam's form changes (ADR 0022, rule core.57)." },
    Pending { clause: 143, unit: PASSKEY, why: "Another system's trusted root named as a signer is a policy naming the account's Boomdrive root, which comes with a member's passkey; the workflow identity verifies under Sigstore's root alone (rule core.33)." },
    Pending { clause: 55, unit: REBUILD, why: "A verifier's rebuild reads no cache entry it did not write, and phase 1 leaves the rebuild to phase 2." },
    Pending { clause: 112, unit: REBUILD, why: "A verifier compares the digests of outputs, and phase 1 leaves the rebuild to phase 2." },
    Pending { clause: 133, unit: REBUILD, why: "A verifier's rebuild reads no compilation's cache another party wrote, and phase 1 leaves the rebuild to phase 2." },
    Pending { clause: 44, unit: PHASE_2, why: "Pushed to or pulling is the installation's own, and every target of bolt 6 is pushed to; the Nix fleet's pull profile, the first that pulls, comes in phase 2." },
    Pending { clause: 126, unit: PHASE_2, why: "The roster is a target's, and no target of bolt 6 holds one; the pull profile's roster comes in phase 2." },
    Pending { clause: 127, unit: PHASE_2, why: "A channel declared by a pattern over branch names, which no unit of phase 1 carves." },
    Pending { clause: 128, unit: PHASE_2, why: "Several promotions in one act, which no unit of phase 1 carves." },
    Pending { clause: 129, unit: PHASE_2, why: "The asker named by an identity the owner's identity provider issued, and phase 1 binds none." },
    Pending { clause: 25, unit: NO_GATE, why: "No act accepts a version: each check of a move works out from the version's claims whether it carries every claim the policy requires, and no claim records it." },
    Pending { clause: 26, unit: NO_GATE, why: "No acceptance claim is attached to an index, so no scenario holds what an acceptance changes; a move attaches its own promotion alone." },
    Pending { clause: 27, unit: NO_GATE, why: "No gate offers or accepts: a host's key counts for a move only through the list its kind names, which the check group and S9 play." },
    Pending { clause: 94, unit: NO_GATE, why: "Nothing is accepted, so nothing accepted is un-accepted: each move is checked again under the policy at the landed head." },
    Pending { clause: 95, unit: NO_GATE, why: "No gate is told of a publish: a publish moves nothing, and main's CI job runs `timber follow` as a step of its own." },
    Pending { clause: 96, unit: NO_GATE, why: "No host holds a gate's key: the policy's move is signed by one of the channel's promoters, and a person's by an approver." },
    Pending { clause: 108, unit: NO_GATE, why: "No host offers and accepts, since nothing accepts; one host's key that offers and moves counts through the lists the policy names." },
    Pending { clause: 130, unit: NO_GATE, why: "No index is told to a gate, so none is judged as told: the policy's move resolves the version's name itself." },
];

/// A part of a clause a scenario cites that waits: the part, the unit
/// that will build it, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub clause: u16,
    pub part: &'static str,
    pub unit: &'static str,
    pub why: &'static str,
}

// One part per line, as the entries are.
#[rustfmt::skip]
pub const PARTS: &[Part] = &[];
