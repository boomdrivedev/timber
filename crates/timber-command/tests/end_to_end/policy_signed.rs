//! A change of who signs a person's move, signed by the owner of the
//! host's own trust domain, over real profiles in one checkout of a
//! scratch repository, its drive's store and its host's ledger in a state
//! directory of its own. The first policy lists `chuck`, the owner, whose
//! plain key signs each act, so they alone sign a person's move of
//! `beta` and `stable`, which name no approvers; then a commit lists
//! `alice` too. `chuck` signs the statement that `timber policy --json`
//! answers, `timber policy --signed` holds it, and it counts on the host
//! while it waits for its store's head. Once `chuck` revokes that key with
//! no head written, it counts for nothing and the change waits again, and
//! `chuck`'s next key signs it once more. Each case of the counted policy
//! is the core's tests' and the conformance suite's. Runs git, so it is in
//! the binary tier
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).

use serde_json::Value;
use timber_command::bindings::For;
use timber_seams::{Digest, Revision};

use crate::machine::Machine;
use crate::person::{host_ledger, Person};
use crate::scratch::{Scratch, MAIN, POLICY_FILE};

/// The policy file: the one component, the host's domain with `chuck` its
/// owner, each of `more`, another principal listed under the domain that
/// may claim a promotion, and `stable`, manual, naming no approvers, so
/// each of them signs a person's move of it.
fn policy(chuck: &Person, more: &[(&str, Digest)]) -> String {
    let mut text = format!(
        "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n{}",
        chuck.listed("chuck")
    );
    for (name, id) in more {
        text.push_str(&format!(
            "[signers.{name}]\nkey = \"{id}@acme\"\nkinds = [\"promotion\"]\n\n"
        ));
    }
    text.push_str("[channels.stable]\npolicy = \"manual\"\n");
    text
}

/// The change of `stable`'s approvers that waits, as `timber policy
/// --json` answers it; null where none does.
fn waits(machine: &Machine) -> Value {
    let answer = machine.answer(For::Policy, &["policy"]);
    let stable = answer["channels"]["value"]["in_force"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["channel"]["name"] == "stable")
        .unwrap_or_else(|| panic!("no stable: {answer}"));
    stable["counted"]["value"]["waits"].clone()
}

/// The change that waits, signed by `person` and recorded with `timber
/// policy --signed`: the record's exit and what it printed.
fn signed_by(machine: &Machine, person: &Person) -> (i32, String) {
    let path = machine.written(&person.yes(&waits(machine)));
    machine.run(For::Policy, &["policy", "--signed", &path])
}

// Requirement: A signed policy whose key was revoked first counts for nothing

#[test]
fn an_owners_signed_policy_counts_on_the_host_until_its_key_is_revoked_before_any_head() {
    let scratch = Scratch::new();
    scratch.named("agentplot/policy-signed");
    let state = scratch.path().join("state");
    let mut chuck = Person::owning(&host_ledger(&state), 1);
    let repo = scratch.repo.clone();
    repo.write(POLICY_FILE, &policy(&chuck, &[]));
    repo.write("site/index.html", "<p>hello</p>");
    repo.commit("feat: the site");
    repo.write(
        POLICY_FILE,
        &policy(&chuck, &[("alice", Digest::of(b"alice"))]),
    );
    let head = Revision::new(repo.commit("chore: alice signs for stable"));
    repo.git(&["push", "-q", "origin", MAIN]);
    let machine = Machine::new(repo, scratch.path().join("a"), state, None, &chuck);
    let change = format!("changes that wait at {head}");

    // The change adding alice waits, chuck its one counted approver.
    let (code, printed) = machine.run(For::Policy, &["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains(&change), "{printed}");
    for channel in ["beta", "stable"] {
        assert!(
            printed.contains(&format!("  {channel} adds alice; signed by one of chuck")),
            "{printed}"
        );
    }

    // chuck signs it, and it counts on the host, with no head of its store.
    let (code, printed) = signed_by(&machine, &chuck);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("it counts for beta, stable"), "{printed}");
    assert!(
        printed.contains("it waits for a head of the store"),
        "{printed}"
    );
    assert_eq!(waits(&machine), Value::Null);

    // chuck's key is revoked before any head holds the signed policy, which
    // then counts for nothing: the change waits for chuck again.
    chuck.changes_key(&machine.ledger(), 2);
    let (code, printed) = machine.run(For::Policy, &["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains(&change), "{printed}");
    assert!(
        printed.contains("  stable adds alice; signed by one of chuck"),
        "{printed}"
    );

    // chuck's next key signs the same change, and it counts.
    let (code, printed) = signed_by(&machine, &chuck);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(waits(&machine), Value::Null);
}
