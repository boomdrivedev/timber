//! A team's own computer, `studio`: an SSH key made in the test, listed in
//! a policy by its public half, and what it signs, told by the real host
//! key half bound beside the fake signer.

use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_fakes::form::ran;
use timber_fakes::{Fakes, NOW};
use timber_seams::{
    BuildId, Check, Claim, ClaimKind, Envelope, NamedSigner, Outcome, Revision, Seams, Signature,
    SignerId, Verdict, IN_TOTO,
};
use timber_verify::profiles::signer::host_key::{pae, HostKey};

/// The name `studio`'s results are recorded under, and its signer's.
pub const STUDIO: &str = "studio";

/// The computer's key.
pub struct Computer(PrivateKey);

impl Computer {
    pub fn new() -> Computer {
        Computer(PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap())
    }

    /// The key as a policy's `ssh` line lists it.
    pub fn ssh(&self) -> String {
        self.0.public_key().to_openssh().unwrap()
    }

    /// The key's fingerprint, as `ssh-keygen -l` prints it.
    pub fn fingerprint(&self) -> String {
        self.0.fingerprint(HashAlg::Sha256).to_string()
    }

    /// `studio`, listed by the key for `kinds` and a verdict of `checks`.
    pub fn listed(&self, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(STUDIO),
            verified_by: self.ssh(),
            kinds: kinds.to_vec(),
            checks: checks.iter().map(|c| Check::new(*c)).collect(),
            root: None,
            installations: None,
            machines: None,
        }
    }

    /// `claim`, of the fakes' repository, signed by the key in the signing
    /// name `namespace`.
    pub fn signed(&self, namespace: &str, claim: &Claim) -> Envelope {
        self.sealed(namespace, crate::world::at_app(claim.clone()).payload())
    }

    fn sealed(&self, namespace: &str, payload: Vec<u8>) -> Envelope {
        let sig = self
            .0
            .sign(namespace, HashAlg::Sha512, &pae(IN_TOTO, &payload))
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .unwrap();
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(STUDIO),
                keyid: String::new(),
                sig: sig.into_bytes(),
                material: None,
            },
        )
    }

    /// `studio`'s pass of `check` on `build` at `revision`, a merge queue's
    /// statement signed in the signing name `namespace`.
    pub fn pass(&self, namespace: &str, revision: &Revision, check: &str, build: &str) -> Verdict {
        let run = ran(revision.as_str(), build, &[(check, Outcome::Pass)]);
        Verdict {
            check: Check::new(check),
            build: BuildId::new(build),
            outcome: Outcome::Pass,
            signer: SignerId::new(STUDIO),
            envelope: self.sealed(namespace, run),
            found: format!("studio's record of {check} on {build}"),
            files: Vec::new(),
            replays: Vec::new(),
        }
    }
}

/// `fakes`' seams, the real host key half bound beside the fake signer.
pub fn seams(fakes: &Fakes) -> Seams {
    let mut seams = fakes.seams();
    seams.signers.push(Box::new(HostKey::at(NOW as i64)));
    seams
}
