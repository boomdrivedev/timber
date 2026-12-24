//! The components the authors declare, each output's build task, the
//! version rule and the projection each output is packed by, as the
//! policy seam answers them at a landed revision, or for a publish at the
//! revision whose gate judged its landing. The core reads no file for
//! them and no checkout (the-policy-is-read-from-a-landed-revision,
//! a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`,
//! `the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

use serde::Serialize;
use timber_seams::{ComponentName, Declarations, Policy, Revision, SeamResult, Seams, UnknownKey};

use crate::{At, History, Judging, Landed};

/// What the one component of a repository that declares none is named.
pub use timber_seams::REPOSITORY_COMPONENT as REPOSITORY;

/// The spaces of the store's names no component's tag may enter
/// (an-artifacts-name-points-at-its-versions-index).
pub use timber_seams::RESERVED;

/// What the repository declares at the landed revision, as `policy`, the
/// one in force or an older revision's as its caller reads it, answers it;
/// asked only of a revision the landing has said is landed, which
/// [`Landed`] proves (a-version-belongs-to-a-declared-component). The
/// policy's absent, refused or unreadable answer is the whole answer.
pub fn declared(policy: &dyn Policy, landed: &Landed) -> SeamResult<Declarations> {
    policy.declarations(landed.revision())
}

/// The policy at the landed revision that a command was asked for, or at
/// its judging revision: the one
/// in force where that is its branch's head in the host's history
/// or that head cannot be read, and an older revision's otherwise, which
/// reads without the keys that timber does not know and names them
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub struct AskedPolicy<'a> {
    policy: Box<dyn Policy + 'a>,
    revision: Revision,
    older: bool,
}

impl<'a> AskedPolicy<'a> {
    pub fn of(seams: &'a Seams, history: &History, at: &dyn At) -> AskedPolicy<'a> {
        let older = history
            .head(at.branch())
            .is_ok_and(|head| head != *at.revision());
        AskedPolicy {
            policy: if older {
                seams.policy.older()
            } else {
                Box::new(seams.policy.as_ref())
            },
            revision: at.revision().clone(),
            older,
        }
    }

    pub fn policy(&self) -> &dyn Policy {
        self.policy.as_ref()
    }

    /// Whether the policy is read as an older revision's.
    pub fn is_older(&self) -> bool {
        self.older
    }

    /// Each key that the policy was read without; none for the one in
    /// force, which is unreadable for such a key.
    pub fn unknown_keys(&self) -> SeamResult<Vec<UnknownKey>> {
        if self.older {
            self.policy.unknown_keys(&self.revision)
        } else {
            Ok(Vec::new())
        }
    }
}

/// Where a publish's declarations were read and what they declare, as its
/// answer names them
/// (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DeclaredAt {
    /// The revision they were read at: the judging revision the landing
    /// names, or the landed revision where it names none.
    pub revision: Revision,
    /// Whether the landing named it as its judging revision.
    pub named: bool,
    /// The landed revision, which the publish names elsewhere in its
    /// JSON.
    #[serde(skip)]
    pub landed: Revision,
    #[serde(flatten)]
    pub declares: Declares,
}

/// What a publish's declarations declare: their components by name, or,
/// for a judging revision with no policy file, no component, by the file
/// it lacks as the policy seam names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Declares {
    Components(Vec<ComponentName>),
    Lacks(String),
}

/// A publish's declarations: where they were read, and what the policy
/// seam answered there, none where the judging revision declares no
/// component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JudgedDeclarations {
    pub at: DeclaredAt,
    pub declarations: Option<Declarations>,
}

/// What a landing is published under: the declarations at its judging
/// revision (the-policy-is-read-from-a-landed-revision). Where the
/// landing names that revision and it holds no policy file, it declares no
/// component, which is an answer and neither absent nor refused
/// (a-publish-records-its-landings-policy-after-its-root-and-before-its-components);
/// where the landing names none, a landed revision with no policy file is
/// the one component, as for [`declared`]
/// (a-version-belongs-to-a-declared-component). The policy's absent,
/// refused or unreadable answer is the whole answer; `policy` is the one in
/// force or an older revision's, as its caller reads it.
pub fn declared_judged(policy: &dyn Policy, judging: &Judging) -> SeamResult<JudgedDeclarations> {
    let declarations = policy.declarations(judging.revision())?;
    let (declares, declarations) = match &declarations.lacks {
        Some(file) if judging.named() => (Declares::Lacks(file.clone()), None),
        _ => {
            let components = &declarations.components;
            let names = components.iter().map(|c| c.name.clone()).collect();
            (Declares::Components(names), Some(declarations))
        }
    };
    Ok(JudgedDeclarations {
        at: DeclaredAt {
            revision: judging.revision().clone(),
            named: judging.named(),
            landed: judging.landed().clone(),
            declares,
        },
        declarations,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_fakes::Fakes;
    use timber_seams::Branch;

    use super::*;

    const JUDGING: &str = "4f2a9c1";
    const LANDED: &str = "7b0e3d9";

    /// The declarations [`LANDED`] is published under, its landing naming
    /// [`JUDGING`] where `named`, and the policy answering `declares` at
    /// the one of them they are read at.
    fn read(named: bool, declares: Declarations) -> JudgedDeclarations {
        let fakes = Fakes::new();
        let (main, landed) = (Branch::new("main"), Revision::new(LANDED));
        let judging = Revision::new(JUDGING);
        let at = if named {
            fakes.landing.land_judged(&main, &landed, &judging);
            &judging
        } else {
            fakes.landing.land(&main, &landed);
            &landed
        };
        fakes.policy.declares_at_revision(at, declares);
        let seams = fakes.seams();
        let landed = Landed::check(seams.landing.as_ref(), &main, &landed).unwrap();
        declared_judged(seams.policy.as_ref(), &landed.judging()).unwrap()
    }

    /// What a revision with no policy file declares, as the policy seam
    /// answers it.
    fn no_file() -> Declarations {
        Declarations {
            lacks: Some("the policy file".into()),
            ..Declarations::one_component()
        }
    }

    #[test]
    fn a_judging_revision_with_no_policy_file_declares_no_component() {
        let read = read(true, no_file());
        assert_eq!(read.declarations, None);
        assert_eq!(
            serde_json::to_value(&read.at).unwrap(),
            json!({ "revision": JUDGING, "named": true, "lacks": "the policy file" })
        );
    }

    #[test]
    fn a_landed_revision_with_no_policy_file_whose_landing_names_none_is_one_component() {
        let read = read(false, no_file());
        assert_eq!(read.declarations, Some(no_file()));
        assert_eq!(
            serde_json::to_value(&read.at).unwrap(),
            json!({ "revision": LANDED, "named": false, "components": ["repository"] })
        );
    }

    #[test]
    fn a_file_with_no_component_is_one_component_under_its_rule() {
        let mut ruled = Declarations::one_component();
        ruled.rule.prerelease = "rc".into();
        for named in [true, false] {
            let read = read(named, ruled.clone());
            assert_eq!(read.declarations.as_ref(), Some(&ruled));
            assert_eq!(
                read.at.declares,
                Declares::Components(vec![ComponentName::new(REPOSITORY)])
            );
        }
    }
}
