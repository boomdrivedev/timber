//! A report counted through a signer of every machine of a pinned trust
//! domain, over the fakes: every other check passing over such a signer
//! (a-policy-signer-names-every-machine-of-its-domain-for-reports).

use timber_seams::{ClaimKind, Digest, Machines, NamedSigner, SignerId};

/// The root that pins the host's local trust domain.
const LOCAL: &str = "local";

/// The signer of every machine of the domain `local` pins, as the policy
/// names it: by its root alone, which no signer profile reads as a key.
fn every_machine() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("machines"),
        verified_by: LOCAL.into(),
        kinds: vec![ClaimKind::Report],
        checks: vec![],
        root: None,
        machines: Some(Machines {
            root: LOCAL.into(),
            domain: Digest::of(b"the local domain's first entry"),
            machine: None,
        }),
    }
}

// Requirement: Every other check passes over a signer of every machine
mod other_checks {
    use serde_json::json;
    use timber_core::check::{Count, WhyWanting};
    use timber_fakes::SignerOp;
    use timber_seams::{AskedOf, ClaimKind, InstallationName, RequiredClaim};

    use super::*;
    use crate::check::{attach, channel, count, published, wanting};
    use crate::world::{version_of, World, HOST};

    /// No signer profile of the world reads a listing of `local`, as no
    /// host's profile reads a root as a key.
    fn unread(world: &World) {
        world.fakes.signer.not_read(LOCAL);
    }

    /// No listing of every machine was asked of the world's signer.
    fn never_asked(world: &World) {
        let asked: Vec<_> = world
            .fakes
            .signer
            .calls()
            .into_iter()
            .filter(|c| c.op == SignerOp::Reads)
            .filter(|c| c.given["listing"]["verified_by"] == LOCAL)
            .collect();
        assert!(asked.is_empty(), "asked {asked:?}");
    }

    #[test]
    fn a_provenance_laptop_made_is_accepted_beside_every_machine() {
        let laptop = crate::check::named(HOST, &[ClaimKind::Provenance], &[]);
        let beside = RequiredClaim {
            signers: vec![laptop, every_machine()],
            ..crate::check::provenance()
        };
        let (world, _) = published(vec![beside]);
        unread(&world);
        let counted = count(&world, &channel(vec![]));
        assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
        never_asked(&world);
    }

    #[test]
    fn an_after_channel_only_every_machine_may_report_for_refuses_naming_the_report() {
        let (world, published) = published(vec![crate::check::provenance()]);
        unread(&world);
        let (_, index) = version_of(&published);
        attach(
            &world,
            index,
            ClaimKind::Report,
            "machines",
            json!({
                "installation": "us",
                "component": "lib",
                "channel": "stable",
                "version": "0.2.0",
                "index": index,
                "runs": index,
                "converged_at": "2026-01-01T00:00:00Z",
                "at": 0,
            }),
        );
        let of_us = RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(InstallationName::new("us")),
            signers: vec![every_machine()],
            asked_of: AskedOf::Every,
        };
        let (_, claim, why) = wanting(count(&world, &channel(vec![of_us.clone()])));
        assert_eq!(claim, of_us);
        assert_eq!(why, WhyWanting::Missing);
        never_asked(&world);
    }
}
