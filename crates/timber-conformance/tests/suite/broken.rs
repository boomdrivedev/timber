//! The store's group over stores that break its contract: each fails the
//! group, reported as any profile's failure is
//! (every-profile-passes-the-one-conformance-suite).

use std::time::Duration;

use timber_conformance::fakes::{OtherBytesRig, WORDS};
use timber_conformance::seams::store::{self, StoreRig};
use timber_conformance::{run, Report, Rig};
use timber_fakes::{FakeStore, Fault, StoreOp, Times};
use timber_seams::{Digest, Envelope, Held, Manifest, Name, Put, SeamResult, Store};

/// A store over the fake that answers every put as not held already.
struct NeverHeldAlready {
    inner: FakeStore,
}

impl Store for NeverHeldAlready {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        let put = self.inner.put_bytes(bytes)?;
        Ok(Put {
            held_already: false,
            ..put
        })
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.inner.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.inner.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.inner.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.inner.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.inner.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.inner.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.inner.read(digest)
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.inner.bytes_of(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.inner.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.inner.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, listed)
    }
}

const NEVER_HELD: &str = "a store that never holds bytes already";

struct NeverHeldAlreadyRig {
    store: NeverHeldAlready,
}

impl Rig for NeverHeldAlreadyRig {
    fn profile(&self) -> String {
        NEVER_HELD.into()
    }
}

impl StoreRig for NeverHeldAlreadyRig {
    fn store(&self) -> &dyn Store {
        &self.store
    }

    fn another(&self) -> Box<dyn Store> {
        Box::new(FakeStore::new())
    }

    fn unreachable(&self) -> String {
        use StoreOp::*;
        for op in [
            PutBytes,
            PutArtifact,
            PutCopy,
            Attach,
            ClaimsOf,
            Name,
            Resolve,
            Read,
        ] {
            self.store
                .inner
                .fault(op, Fault::Unreadable(WORDS.into()), Times::UntilHealed);
        }
        WORDS.into()
    }

    fn settles_within(&self) -> Duration {
        Duration::ZERO
    }

    fn names_conditional(&self) -> bool {
        true
    }

    fn now(&self) -> u64 {
        self.store.inner.contents().now()
    }

    fn later(&self) {
        self.store.inner.clock(self.now() + 1);
    }
}

fn failed(report: &Report, profile: &str, scenarios: &[&str]) -> String {
    assert!(!report.passed(), "{report}");
    let failed: Vec<&str> = report.failures.iter().map(|f| f.scenario).collect();
    assert_eq!(failed, scenarios, "{report}");
    let text = report.to_string();
    assert!(
        text.starts_with(&format!(
            "the store group over the profile `{profile}`: {} of {} scenarios failed",
            scenarios.len(),
            store::scenarios().len()
        )),
        "{text}"
    );
    text
}

#[test]
fn a_store_that_never_holds_bytes_already_fails_naming_the_bytes_put_twice() {
    let report = run(store::GROUP, &store::scenarios(), &|| {
        Box::new(NeverHeldAlreadyRig {
            store: NeverHeldAlready {
                inner: FakeStore::new(),
            },
        })
    });
    let text = failed(&report, NEVER_HELD, &["the same bytes put twice"]);
    assert_eq!(report.failures[0].cites, [1, 5, 66]);
    for words in [
        "- `the same bytes put twice` (clauses 1, 5, 66): ",
        "the second put answered Put { digest: ",
        "held_already: false }",
    ] {
        assert!(text.contains(words), "{text}\ndoes not say: {words}");
    }
    let caught = std::panic::catch_unwind(|| report.assert()).expect_err("it passed");
    let said = caught.downcast_ref::<String>().expect("the report's words");
    assert_eq!(said, &text);
}

#[test]
fn a_store_holding_other_bytes_under_a_digest_fails_naming_what_it_read() {
    const OTHER: &str = "a store holding other bytes under a digest";
    let report = run(store::GROUP, &store::scenarios(), &|| {
        Box::new(OtherBytesRig::named(OTHER))
    });
    let text = failed(
        &report,
        OTHER,
        &[
            "the same bytes put twice",
            "bytes read back",
            "an upstream name at an artifact",
            "a signed result read back by its name",
        ],
    );
    for words in [
        "- `the same bytes put twice` (clauses 1, 5, 66): ",
        "- `bytes read back` (clauses 1, 72, 73): ",
        "the first read answered bytes whose digest is",
        &format!(
            "read of the bytes put answered {:?}",
            String::from_utf8_lossy(OtherBytesRig::OTHER)
        ),
    ] {
        assert!(text.contains(words), "{text}\ndoes not say: {words}");
    }
}
