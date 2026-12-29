//! The example of a version's proof that the site's guide to targets shows,
//! which whoever builds a deploy tool reads a proof by: each kept file is the
//! one that [`made`] makes, byte for byte, and what the guide says of it
//! holds. `cargo run -p timber-verify --example version_proof` writes the
//! files again.

use std::path::Path;

use ssh_key::{PublicKey, SshSig};
use timber_seams::{Envelope, Proof, IN_TOTO};
use timber_verify::index;
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE, RESULT_NAMESPACE};
use timber_verify::provenance::Carried;

mod made;

fn kept(file: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(made::KEPT)
        .join(file);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn proof_example_is_the_one_made_here() {
    for (file, bytes) in made::files() {
        // No message with the bytes, which would fill the test's output.
        assert!(kept(file) == bytes, "{file} is not as it is made");
    }
}

/// The public key that `allowed_signers` gives `signer` in `namespace`.
fn listed(signer: &str, namespace: &str) -> PublicKey {
    let lines = String::from_utf8(kept("allowed_signers")).unwrap();
    let begins = format!("{signer} namespaces=\"{namespace}\" ");
    let key = lines.lines().find_map(|line| line.strip_prefix(&begins));
    PublicKey::from_openssh(key.unwrap()).unwrap()
}

fn verifies(envelope: &Envelope, signer: &str, namespace: &str) -> bool {
    let sig = &envelope.sole().unwrap().sig;
    let sig = SshSig::from_pem(sig).unwrap();
    let signed = pae(IN_TOTO, &envelope.payload);
    listed(signer, namespace)
        .verify(namespace, &signed, &sig)
        .is_ok()
}

/// The proof reads in this timber, its index names two files beside the
/// notes, and each signature verifies under the key that is kept beside it:
/// the publisher's records and moves, and the result that each file's build
/// record carries.
#[test]
fn proof_example_verifies_under_the_keys_beside_it() {
    let proof: Proof = serde_json::from_slice(&kept("proof.json")).unwrap();
    let [(digest, bytes)] = &proof.indexes.iter().collect::<Vec<_>>()[..] else {
        panic!("one index");
    };
    assert_eq!(timber_seams::Digest::of(&bytes.0), **digest);
    let files = index::read(&bytes.0).unwrap();
    let files = files.artifacts().iter();
    let files = files.filter(|a| a.meta.ecosystem().as_str() == "file");
    assert_eq!(files.count(), 2);

    // The link, each file's record and the notes'.
    assert_eq!((proof.claims.len(), proof.moves.len()), (4, 2));
    let mut results = 0;
    for envelope in proof.claims.iter().chain(&proof.moves) {
        assert!(verifies(envelope, "host", NAMESPACE));
        let statement: serde_json::Value = serde_json::from_slice(&envelope.payload).unwrap();
        let carried = &statement["predicate"]["body"]["carried"];
        for carried in carried.as_array().into_iter().flatten() {
            let carried: Carried = serde_json::from_value(carried.clone()).unwrap();
            assert!(verifies(&carried.envelope, "queue", RESULT_NAMESPACE));
            results += 1;
        }
    }
    assert_eq!(results, 2);
}
