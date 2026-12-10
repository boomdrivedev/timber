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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citations;

    #[test]
    fn store_naming_leaves_the_register() {
        assert!(
            !PENDING.iter().any(|p| p.clause == 138),
            "138 is cited, and still in the register"
        );
        assert!(citations().iter().any(|c| c.cites.contains(&138)));
    }

    #[test]
    fn cargos_registry_takes_137s_range_and_closure_out_of_the_register() {
        assert!(
            !PENDING.iter().any(|p| p.clause == 137),
            "137 is cited, and still in the register"
        );
        let parts: Vec<&Part> = PARTS.iter().filter(|p| p.clause == 137).collect();
        assert_eq!(parts, Vec::<&Part>::new(), "137's range and closure wait");
        let layouts: Vec<&str> = citations()
            .iter()
            .filter(|c| c.group == "layouts" && c.cites.contains(&137))
            .map(|c| c.name)
            .collect();
        for scenario in [
            "the newest admitted within a range",
            "a pinned version's dependencies, two levels down",
        ] {
            assert!(layouts.contains(&scenario), "{scenario} cites no 137");
        }
    }

    #[test]
    fn the_nix_cache_target_leaves_the_register_naming_who_cites_the_rest() {
        let cited: Vec<u16> = citations()
            .iter()
            .flat_map(|c| c.cites.iter().copied())
            .collect();
        for clause in [42, 45, 119, 136] {
            assert!(cited.contains(&clause), "{clause} is cited by no scenario");
            assert!(
                !PENDING.iter().any(|p| p.clause == clause),
                "{clause} is cited, and still in the register"
            );
        }
        let unit = |clause: u16| {
            PENDING
                .iter()
                .find(|p| p.clause == clause)
                .unwrap_or_else(|| panic!("{clause} is not in the register"))
                .unit
        };
        for clause in [44, 126] {
            assert_eq!(unit(clause), PHASE_2, "{clause} waits on another unit");
        }
        for why in PENDING
            .iter()
            .map(|p| p.why)
            .chain(PARTS.iter().map(|p| p.why))
        {
            assert!(
                !why.contains("leaves every target"),
                "an entry still leaves every target to phase 2: {why}"
            );
        }
    }

    #[test]
    fn installations_in_status_leave_the_register_with_98_cited_and_no_part_of_132_or_134_waiting()
    {
        assert!(
            citations()
                .iter()
                .any(|c| c.group == "status" && c.cites.contains(&98)),
            "no scenario of the status group cites 98"
        );
        assert!(
            !PENDING.iter().any(|p| p.clause == 98),
            "98 is cited, and still in the register"
        );
        let parts: Vec<&Part> = PARTS
            .iter()
            .filter(|p| [132, 134].contains(&p.clause))
            .collect();
        assert_eq!(parts, Vec::<&Part>::new(), "a part of 132 or 134 waits");
        for unit in PENDING
            .iter()
            .map(|p| p.unit)
            .chain(PARTS.iter().map(|p| p.unit))
        {
            assert!(
                !unit.contains("installations in status"),
                "an entry still waits on installations in status: {unit}"
            );
        }
    }

    #[test]
    fn the_clauses_the_statement_added_through_143_wait_named() {
        let cited: Vec<u16> = citations()
            .iter()
            .flat_map(|c| c.cites.iter().copied())
            .collect();
        assert!(
            citations()
                .iter()
                .any(|c| c.group == "signer" && c.cites.contains(&142)),
            "no scenario of the signer group cites 142"
        );
        assert!(
            !PENDING.iter().any(|p| p.clause == 142),
            "142 is cited, and still in the register"
        );
        for (clause, waits_on) in [(141, CATALOGUED), (143, PASSKEY)] {
            assert!(!cited.contains(&clause), "{clause} is cited");
            let entry = PENDING
                .iter()
                .find(|p| p.clause == clause)
                .unwrap_or_else(|| panic!("{clause} is not in the register"));
            assert_eq!(entry.unit, waits_on, "{clause} waits on another unit");
            assert!(!entry.why.trim().is_empty(), "{clause} waits for no reason");
        }
    }

    #[test]
    fn the_publishs_link_cites_144_and_leaves_the_register() {
        assert!(
            citations()
                .iter()
                .any(|c| c.group == "publish" && c.cites.contains(&144)),
            "no scenario of the publish group cites 144"
        );
        assert!(
            !PENDING.iter().any(|p| p.clause == 144),
            "144 is cited, and still in the register"
        );
        assert!(
            !PARTS.iter().any(|p| p.clause == 144),
            "a part of 144 waits"
        );
        let catalogued = PENDING
            .iter()
            .find(|p| p.clause == 141)
            .expect("141 is not in the register");
        assert_eq!(catalogued.unit, CATALOGUED, "141 waits on another unit");
        assert!(
            catalogued.why.contains("link") && catalogued.why.contains("in-toto's Link"),
            "141's reason names no publish's link among the kinds that move: {}",
            catalogued.why
        );
    }

    #[test]
    fn the_clan_push_profile_leaves_the_register_with_s16_citing_41_and_97() {
        let s16: Vec<&[u16]> = citations()
            .iter()
            .filter(|c| c.group == "after" && c.plays == Some("S16"))
            .map(|c| c.cites)
            .collect();
        assert_eq!(s16.len(), 1, "the after group plays S16 other than once");
        for clause in [41, 97] {
            assert!(s16[0].contains(&clause), "S16 cites no {clause}");
            assert!(
                !PENDING.iter().any(|p| p.clause == clause),
                "{clause} is cited, and still in the register"
            );
        }
        for unit in PENDING
            .iter()
            .map(|p| p.unit)
            .chain(PARTS.iter().map(|p| p.unit))
        {
            assert!(
                !unit.contains("clan push profile"),
                "an entry still waits on the clan push profile: {unit}"
            );
        }
    }
}
