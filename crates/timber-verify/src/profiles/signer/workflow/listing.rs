//! A workflow identity as a policy lists it (C.9): one workflow on one ref
//! of one repository, as GitHub Actions' token issuer names a run of it,
//! `https://github.com/<owner>/<repo>/.github/workflows/<file>@<ref>`.
//! The identity names the ref, so the same workflow on another branch is
//! another identity; the issuer is GitHub Actions' alone, which the
//! profile fixes for a listing of this form.

use std::fmt;

use timber_seams::{NamedSigner, SeamError, SeamResult};

/// GitHub Actions' token issuer, the one issuer a listing of this form is
/// told by.
pub const ISSUER: &str = "https://token.actions.githubusercontent.com";

/// What every listing of this form begins with.
const GITHUB: &str = "https://github.com/";

/// What separates a listing's repository from its workflow file.
const WORKFLOWS: &str = "/.github/workflows/";

/// The form a workflow identity takes, as every refusal of a listing says
/// it.
const FORM: &str = "a workflow identity is \
                    https://github.com/<owner>/<repo>/.github/workflows/<file>@<ref>";

/// One workflow on one ref, by the identity its runs' certificates name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowIdentity {
    text: String,
}

/// Whether `text` is a listing of this profile's form: it begins
/// `https://github.com/` and holds `/.github/workflows/`, whether or not
/// the rest of it parses.
pub fn means_workflow(text: &str) -> bool {
    text.starts_with(GITHUB) && text.contains(WORKFLOWS)
}

impl WorkflowIdentity {
    /// `text` as a workflow identity, or the words saying why it is none.
    pub fn parse(text: &str) -> Result<WorkflowIdentity, String> {
        let broken = |why: &str| format!("{text} {why}; {FORM}");
        let Some(rest) = text.strip_prefix(GITHUB) else {
            return Err(broken("does not begin https://github.com/"));
        };
        let Some((repository, workflow)) = rest.split_once(WORKFLOWS) else {
            return Err(broken("names no workflow under /.github/workflows/"));
        };
        match repository.split('/').collect::<Vec<_>>()[..] {
            [owner, repo] if is_name(owner) && is_name(repo) => {}
            _ => return Err(broken("names no repository as <owner>/<repo>")),
        }
        let Some((file, reference)) = workflow.split_once('@') else {
            return Err(broken("names no ref"));
        };
        if !is_name(file) {
            return Err(broken("names no workflow file"));
        }
        if !reference.starts_with("refs/")
            || reference.len() == "refs/".len()
            || reference.chars().any(char::is_whitespace)
        {
            return Err(broken("names no ref beginning refs/"));
        }
        Ok(WorkflowIdentity {
            text: text.to_string(),
        })
    }

    /// The identity as written, which a certificate's subject names.
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for WorkflowIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// A repository's, an owner's or a file's name: no slash, no `@`, no
/// whitespace, and not empty.
fn is_name(text: &str) -> bool {
    !text.is_empty() && !text.contains(['/', '@']) && !text.chars().any(char::is_whitespace)
}

/// The workflow identity `listing` names, none for a listing of another
/// profile's form, and unreadable naming the signer and its listing for
/// one of this form that does not parse
/// (`a-listed-signer-that-cannot-be-read-is-unreadable`).
pub fn listed(listing: &NamedSigner) -> SeamResult<Option<WorkflowIdentity>> {
    if !means_workflow(&listing.verified_by) {
        return Ok(None);
    }
    WorkflowIdentity::parse(&listing.verified_by)
        .map(Some)
        .map_err(|words| {
            SeamError::unreadable(
                &super::Workflow::source(),
                format!(
                    "the workflow identity the policy lists for the signer {}",
                    listing.id
                ),
                Some(words),
            )
        })
}

#[cfg(test)]
mod tests {
    use timber_seams::{ClaimKind, SignerId};

    use super::*;

    const MAIN: &str = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main";

    fn main_listed(verified_by: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new("main"),
            verified_by: verified_by.into(),
            kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    #[test]
    fn a_workflow_on_a_ref_is_its_identity() {
        let identity = WorkflowIdentity::parse(MAIN).unwrap();
        assert_eq!(identity.as_str(), MAIN);
        assert_eq!(identity.to_string(), MAIN);
        assert_eq!(listed(&main_listed(MAIN)), Ok(Some(identity)));
        let tag = "https://github.com/acme/shop/.github/workflows/release.yml@refs/tags/v1.0.0";
        assert!(WorkflowIdentity::parse(tag).is_ok());
    }

    #[test]
    fn the_profile_reads_a_listing_naming_a_github_workflow_and_no_other() {
        for (text, reads) in [
            (MAIN, true),
            ("https://github.com/acme/shop/.github/workflows/ci.yml", true),
            ("https://github.com/acme/.github/workflows/@", true),
            ("hello", false),
            ("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl host@laptop", false),
            ("arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab", false),
            ("https://gitlab.com/acme/shop/.github/workflows/ci.yml@refs/heads/main", false),
            ("https://github.com/acme/shop", false),
        ] {
            assert_eq!(means_workflow(text), reads, "{text}");
            if !reads {
                assert_eq!(listed(&main_listed(text)), Ok(None), "{text}");
            }
        }
    }

    // Requirement: A workflow identity is listed by its identity

    /// The one question a case asks, `verify`, and its answer, in the
    /// words the command line prints for a person, as the binary's table
    /// of wrong cases renders a question and its answer.
    fn verify_answers(answer: SeamResult<Option<WorkflowIdentity>>) -> String {
        match answer {
            Ok(_) => "verify: answered\n".to_string(),
            Err(not) => format!("verify: {not}\n"),
        }
    }

    /// Each case of `wrong/`, a listing of this profile's form with one
    /// kind of refusal, read as `main`'s listing and the answer compared
    /// with its snapshot (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_wrong_listing_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.txt", |case| {
                let text = std::fs::read_to_string(case).unwrap();
                let listing = main_listed(text.trim_end_matches('\n'));
                assert!(means_workflow(&listing.verified_by), "{case:?} is of another form");
                insta::assert_snapshot!(verify_answers(listed(&listing)));
            });
        });
    }
}
