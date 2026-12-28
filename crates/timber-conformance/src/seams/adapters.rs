//! The adapters' group: the binding's one maker of targets from the
//! repository's definitions, which answers a target that applies through
//! a definition that reads, and a definition it cannot read unreadable
//! naming its table and the key, before any target is asked
//! (timber-meets-each-system-through-an-adapter). The fake maker runs it
//! as the real one does (a-fake-is-proved-by-its-seams-suite-alone).

use serde_json::Value;
use timber_seams::{
    Adapters, Digest, Given, Installation, Seam, SeamError, TargetProfile, Verified,
};

use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "adapters";

/// A maker of targets from definitions, made new for each scenario.
pub trait AdaptersRig: Rig {
    fn adapters(&self) -> &dyn Adapters;

    /// An adapter's name and the repository's definition of it as written,
    /// one that reads.
    fn definition(&self) -> (TargetProfile, Value);

    /// An adapter's name, a definition of it holding one key no
    /// definition holds, and that key.
    fn foreign_definition(&self) -> (TargetProfile, Value, String);

    /// An installation whose target table gives the definition's settings.
    fn installation(&self) -> Installation;

    /// The version at `digest`, verified as the core hands it to a target
    /// after its verify (a-reconciler-verifies-before-every-apply).
    fn verified(&self, digest: &Digest) -> Verified;
}

pub fn scenarios() -> Vec<Scenario<dyn AdaptersRig>> {
    vec![
        Scenario {
            name: "a definition the maker reads",
            plays: None,
            cites: &[92],
            run: a_definition_the_maker_reads,
        },
        Scenario {
            name: "a definition the maker cannot read",
            plays: None,
            cites: &[92],
            run: a_definition_the_maker_cannot_read,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
    ]
}

fn a_definition_the_maker_reads(rig: &dyn AdaptersRig) {
    let (name, definition) = rig.definition();
    let target = ok(
        rig.adapters().defined(&name, &definition),
        &format!("the maker of a definition of {name} that reads"),
    );
    let installation = rig.installation();
    let head = Digest::of(b"the head");
    assert_eq!(
        ok(
            target.desired(&installation, &|| Ok(head.clone())),
            "desired of the target made"
        ),
        head,
        "the target made answered another digest than the head handed"
    );
    ok(
        target.apply(&installation, &rig.verified(&head), &Given::none()),
        "apply of the target made",
    );
    assert_eq!(
        ok(
            target.current(&installation, &Given::none()),
            "current of the target made"
        ),
        head,
        "the target made runs another digest than it applied"
    );
    let running = ok(
        target.report(&installation, &Given::none()),
        "report of the target made",
    );
    assert_eq!(running.digest, head, "the report names another digest");
    assert!(
        !running.converged_at.is_empty(),
        "the report says no time it converged: {running:?}"
    );
}

fn a_definition_the_maker_cannot_read(rig: &dyn AdaptersRig) {
    let (name, definition, key) = rig.foreign_definition();
    let table = format!("[adapters.{name}]");
    match rig.adapters().defined(&name, &definition) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{u:?}");
            let words = format!("{} {}", u.what, u.said.clone().unwrap_or_default());
            assert!(words.contains(&table), "the maker named no {table}: {u:?}");
            assert!(words.contains(&key), "the maker named no {key}: {u:?}");
        }
        Err(not) => panic!("the maker of a definition holding {key} answered {not:?}"),
        Ok(_) => panic!("the maker made a target of a definition holding {key}"),
    }
}
