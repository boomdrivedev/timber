//! Why a claim that a listed signer made counts for nothing by what it
//! names: the one set of words that every refusal over a claim's names has
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Address, ClaimKind, ComponentName, Digest};

/// What is wrong with the names of a claim, each with what the claim was read
/// for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Misnamed {
    /// It names another repository. `read_for` is an address, or the owner
    /// and name where the check knows no host.
    Repository { named: Address, read_for: String },
    /// It names another component.
    Component {
        named: ComponentName,
        read_for: ComponentName,
    },
    /// It says that its repository has no address.
    NoAddress { read_for: String },
    /// It says that its repository has no address, as the one that it was read
    /// for has none, and another key than this computer's own signed it.
    NotSignedHere,
    /// It names no repository, as another builder's record may.
    NotNamed { read_for: String },
}

/// A claim that counts for nothing by its names: its envelope's digest, its
/// kind and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MisnamedClaim {
    pub claim: Digest,
    pub kind: ClaimKind,
    pub why: Misnamed,
}

/// The words by which a person knows a claim of `kind`.
fn noun(kind: ClaimKind) -> &'static str {
    match kind {
        ClaimKind::Provenance => "build record",
        ClaimKind::Promotion => "move",
        ClaimKind::LayoutPolicy => "layout policy",
        ClaimKind::PolicyChange => "signed policy",
        ClaimKind::PolicyLanding => "policy record",
        ClaimKind::Verdict => "signed result",
        other => other.name(),
    }
}

/// What makes a claim of `kind` that names its repository.
fn remedy(kind: ClaimKind) -> &'static str {
    match kind {
        ClaimKind::Promotion | ClaimKind::PolicyChange => {
            "ask for the statement again and sign that one"
        }
        ClaimKind::PolicyLanding => "land the policy again",
        ClaimKind::Report => "apply the version again",
        ClaimKind::Test => "run the test again",
        ClaimKind::Verdict => "run its checks again with the merge queue's newest version",
        _ => "publish the version again",
    }
}

impl fmt::Display for MisnamedClaim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} {} ", noun(self.kind), self.claim)?;
        match &self.why {
            Misnamed::Repository { named, read_for } => {
                write!(
                    f,
                    "names the repository {named}, and it was read for {read_for}"
                )
            }
            Misnamed::Component { named, read_for } => {
                write!(
                    f,
                    "names the component {named}, and it was read for {read_for}"
                )
            }
            Misnamed::NoAddress { read_for } => write!(
                f,
                "says that its repository has no address, and it was read for {read_for}; give the \
                 repository a remote and {}",
                remedy(self.kind)
            ),
            Misnamed::NotSignedHere => write!(
                f,
                "is of a repository with no address, as this one is, and another key than this \
                 computer's own signed it, so nothing says that the two are one repository; give \
                 the repository a remote and {}",
                remedy(self.kind)
            ),
            Misnamed::NotNamed { read_for } => write!(
                f,
                "names no repository, and it was read for {read_for}; {}",
                remedy(self.kind)
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Branch, Revision, SeamError, Unbuilt, Why};

    fn misnamed(kind: ClaimKind, why: Misnamed) -> MisnamedClaim {
        MisnamedClaim {
            claim: Digest::of(b"a claim"),
            kind,
            why,
        }
    }

    const SHOP: &str = "https://github.com/acme/shop";

    /// Each refusal over a claim's names has the claim's digest and kind, what
    /// it names and what it was read for, and reads back the same.
    #[test]
    fn names_refusal_says_what_is_named_and_what_it_was_read_for() {
        let claim = Digest::of(b"a claim");
        for (refused, words) in [
            (
                misnamed(
                    ClaimKind::Promotion,
                    Misnamed::Repository {
                        named: Address::parse("https://github.com/acme/site").unwrap(),
                        read_for: SHOP.into(),
                    },
                ),
                format!(
                    "the move {claim} names the repository https://github.com/acme/site, and it \
                     was read for {SHOP}"
                ),
            ),
            (
                misnamed(
                    ClaimKind::Provenance,
                    Misnamed::Component {
                        named: ComponentName::new("lib"),
                        read_for: ComponentName::new("web"),
                    },
                ),
                format!(
                    "the build record {claim} names the component lib, and it was read for web"
                ),
            ),
        ] {
            assert_eq!(refused.to_string(), words);
            assert_eq!(Why::Misnamed(refused.clone()).to_string(), words);
            crate::round_trip(Why::Misnamed(refused));
        }
    }

    /// A claim with no address, and one that names nothing, are told with
    /// what to do.
    #[test]
    fn names_refusal_says_what_to_do_for_a_claim_with_no_name() {
        let no_address = Misnamed::NoAddress {
            read_for: SHOP.into(),
        };
        let not_named = Misnamed::NotNamed {
            read_for: SHOP.into(),
        };
        let words = |kind, why: &Misnamed| misnamed(kind, why.clone()).to_string();
        let built = words(ClaimKind::Provenance, &no_address);
        assert!(built.contains("its repository has no address"), "{built}");
        assert!(built.ends_with("publish the version again"), "{built}");
        for (kind, remedy) in [
            (ClaimKind::Provenance, "publish the version again"),
            (ClaimKind::Link, "publish the version again"),
            (ClaimKind::LayoutPolicy, "publish the version again"),
            (
                ClaimKind::Promotion,
                "ask for the statement again and sign that one",
            ),
            (
                ClaimKind::PolicyChange,
                "ask for the statement again and sign that one",
            ),
            (ClaimKind::Report, "apply the version again"),
        ] {
            let said = words(kind, &not_named);
            assert!(said.contains("names no repository"), "{said}");
            assert!(said.contains(SHOP), "{said}");
            assert!(said.ends_with(remedy), "{said}");
        }
    }

    /// A result by another computer's key, where neither side has an address,
    /// is told so, with what to do.
    #[test]
    fn names_refusal_of_another_computers_result_says_what_to_do() {
        let refused = misnamed(ClaimKind::Verdict, Misnamed::NotSignedHere);
        let said = refused.to_string();
        for part in [
            "another key than this computer's own",
            "give the repository a remote",
        ] {
            assert!(said.contains(part), "{part} is not in: {said}");
        }
        crate::round_trip(Why::Misnamed(refused));
    }

    /// The refusal of an artifact's build record has the same words.
    #[test]
    fn names_refusal_of_a_build_record_has_the_same_words() {
        let refused = misnamed(
            ClaimKind::Provenance,
            Misnamed::NotNamed {
                read_for: SHOP.into(),
            },
        );
        let why = Why::BuildRecord {
            artifact: Digest::of(b"an artifact"),
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            why: Unbuilt::Misnamed(refused.clone()),
        };
        let said = SeamError::refused(
            &crate::Source::new(crate::Seam::Policy, "bound"),
            why.clone(),
            None,
        )
        .to_string();
        assert!(said.ends_with(&refused.to_string()), "{said}");
        assert!(!said.contains("made in a run"), "{said}");
        crate::round_trip(why);
    }
}
