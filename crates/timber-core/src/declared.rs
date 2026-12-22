//! The components the authors declare, each output's build task, the
//! version rule and the projection each output is packed by, as the
//! policy seam answers them at a landed revision, or for a publish at the
//! revision whose gate judged its landing. The core reads no file for
//! them and no checkout (the-policy-is-read-from-a-landed-revision,
//! a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`,
//! `the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

use serde::Serialize;
use timber_seams::{ComponentName, Declarations, Revision, SeamResult, Seams};

use crate::{At, Judging, Landed};

/// What the one component of a repository that declares none is named.
pub use timber_seams::REPOSITORY_COMPONENT as REPOSITORY;

/// The spaces of the store's names no component's tag may enter
/// (an-artifacts-name-points-at-its-versions-index).
pub use timber_seams::RESERVED;

/// What the repository declares at the landed revision, as the policy
/// seam answers it; asked only of a revision the landing has said is
/// landed, which [`Landed`] proves
/// (a-version-belongs-to-a-declared-component). The policy's absent,
/// refused or unreadable answer is the whole answer.
pub fn declared(seams: &Seams, landed: &Landed) -> SeamResult<Declarations> {
    seams.policy.declarations(landed.revision())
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
/// refused or unreadable answer is the whole answer.
pub fn declared_judged(seams: &Seams, judging: &Judging) -> SeamResult<JudgedDeclarations> {
    let declarations = seams.policy.declarations(judging.revision())?;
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
        declared_judged(&seams, &landed.judging()).unwrap()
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
