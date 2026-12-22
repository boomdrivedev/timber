//! The signer group over the profile of a person's key: a person's keys
//! made in software, a security key, a passkey and a plain key, held by a
//! fake of the keys of the host's ledgers
//! (every-profile-passes-the-one-conformance-suite,
//! a-person-signs-each-act-with-the-key-itself).

use std::cell::Cell;

use timber::profiles::signer::person_key::PersonKey;
use timber_conformance::seams::signer::{self, SignerRig};
use timber_conformance::{not_applicable, run, Rig};
use timber_fakes::{FakeDriveStore, FakeKeys};
use timber_seams::domain::KeyLine;
use timber_seams::{
    Claim, ClaimKind, Digest, Envelope, Made, Member, NamedSigner, Ran, Root, SeamError,
    SeamResult, Signature, Signer, SignerId, IN_TOTO,
};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE};
use weir_sign::soft::{Made as Soft, SoftKey};

/// Why the scenario of an expired identity is not one a person plays.
const EXPIRED: &str = "a person's key has no standing that lapses by a time: the ledger's order \
                       tells whether an act of it counts, which the core asks";

/// Why the scenario of a signer that cannot be reached is not one a person
/// plays.
const UNREACHABLE: &str = "a person's verify reaches no service of its own, and the profile signs \
                           nothing; a ledger that cannot be read is the profile's own test";

/// The person the rig's identity is.
const CHUCK: &str = "chuck";

/// The domain that the listing's root pins, and another that it does not.
fn acme() -> Digest {
    Digest::of(b"acme's first entry")
}

fn elsewhere() -> Digest {
    Digest::of(b"another account's first entry")
}

/// The person's one signature over `claim`, by `key`, as they sign it for
/// themself.
fn signed(claim: &Claim, key: &SoftKey) -> Envelope {
    let payload = claim.payload();
    let sig = key.sign(NAMESPACE, &pae(IN_TOTO, &payload));
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new(CHUCK),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    )
}

/// The signer the group signs and verifies through: the person's key, which
/// signs while it is at hand, and the profile, which verifies and reads.
struct KeyAndProfile {
    key: SoftKey,
    at_hand: Cell<bool>,
    profile: PersonKey,
}

impl Signer for KeyAndProfile {
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        if self.at_hand.get() && identity.as_str() == CHUCK {
            return Ok(signed(claim, &self.key));
        }
        let absent = self.profile.sign(claim, identity);
        assert!(
            matches!(absent, Err(SeamError::Absent(_))),
            "the profile signed: {absent:?}"
        );
        absent
    }

    fn verify(&self, attestation: &Envelope, signers: &[NamedSigner]) -> SeamResult<Made> {
        self.profile.verify(attestation, signers)
    }

    fn reads(&self, listing: &NamedSigner) -> bool {
        self.profile.reads(listing)
    }
}

/// The signer group's rig: `chuck`, whose key a fake ledger of `acme`'s
/// domain holds, and another key of theirs that another domain's holds.
struct SoftRig {
    signer: KeyAndProfile,
    member: Member,
    other: SoftKey,
    keys: FakeKeys,
}

impl SoftRig {
    fn new(made: Soft) -> SoftRig {
        let (key, other) = (SoftKey::new(made, 7), SoftKey::new(made, 8));
        let principal = Digest::of(b"chuck's first key event");
        let member = |key: &SoftKey| Member {
            principal: principal.clone(),
            key: KeyLine::new(weir_sign::key_line(&key.public_key())),
            touch: made != Soft::Plain,
        };
        let keys = FakeKeys::new(&FakeDriveStore::new());
        keys.holds(&acme(), &member(&key), 12);
        keys.holds(&elsewhere(), &member(&other), 3);
        SoftRig {
            member: member(&key),
            signer: KeyAndProfile {
                key,
                at_hand: Cell::new(true),
                profile: PersonKey::new(Box::new(keys.clone())),
            },
            other,
            keys,
        }
    }

    /// `id` listed as `principal` under `acme`, for every kind a scenario
    /// signs.
    fn listed(id: &SignerId, principal: &Digest) -> NamedSigner {
        NamedSigner {
            id: id.clone(),
            verified_by: format!("{principal}@acme"),
            kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
            checks: vec![],
            root: Some(Root {
                name: "acme".into(),
                domain: acme(),
            }),
            machines: None,
        }
    }
}

impl Rig for SoftRig {
    fn profile(&self) -> String {
        PersonKey::source().profile
    }
}

impl SignerRig for SoftRig {
    fn signer(&self) -> &dyn Signer {
        &self.signer
    }

    fn identity(&self) -> SignerId {
        SignerId::new(CHUCK)
    }

    fn named(&self, identity: &SignerId) -> NamedSigner {
        SoftRig::listed(identity, &self.member.principal)
    }

    fn ran(&self) -> Option<Ran> {
        None
    }

    fn member(&self) -> Option<Member> {
        Some(self.member.clone())
    }

    fn stranger(&self) -> NamedSigner {
        SoftRig::listed(
            &SignerId::new("a stranger"),
            &Digest::of(b"another person's first key event"),
        )
    }

    fn no_identity(&self) {
        self.signer.at_hand.set(false);
    }

    fn expire(&self, _: &SignerId) {
        not_applicable(EXPIRED)
    }

    fn unreachable(&self) -> String {
        not_applicable(UNREACHABLE)
    }

    /// The fake keys are the only thing the profile asks, and they are the
    /// host's own ledgers: no service is left to take away.
    fn offline(&self) {}

    fn signed_elsewhere(&self, claim: &Claim) -> Envelope {
        signed(claim, &self.other)
    }

    fn revoke(&self) {
        self.keys.revokes(&acme(), &self.member.key, 35);
    }
}

#[test]
fn a_persons_own_key_keeps_the_signers_contract() {
    for made in [Soft::EcdsaSk, Soft::Ed25519Sk, Soft::Passkey, Soft::Plain] {
        let report = run(signer::GROUP, &signer::scenarios(), &|| {
            Box::new(SoftRig::new(made))
        });
        report.assert();
        assert_eq!(report.profile, "person's key");
        assert_eq!(report.ran, signer::scenarios().len());
        let not_applicable: Vec<(&str, &str)> = report
            .not_applicable
            .iter()
            .map(|n| (n.scenario, n.why.as_str()))
            .collect();
        assert_eq!(
            not_applicable,
            [
                ("an expired identity", EXPIRED),
                ("a signer that cannot be reached", UNREACHABLE),
            ],
            "{made:?}: {report}"
        );
    }
}
