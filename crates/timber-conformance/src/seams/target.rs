//! A target's group: what an installation should run and what it runs, an
//! apply and its report, an empty channel answered as empty, and an
//! installation handed a version only through its channel
//! (a-channel-moves-only-from-the-version-it-is-at), as far as a target
//! keeps them; below the marker, a target that holds no marker of what it
//! applied, a table holding a key the target does not read, the
//! credentials the target is handed reaching its tool, each and no other,
//! the settings that name outputs, and what gives the credentials where it
//! runs an installation
//! (timber-keeps-no-credential,
//! absent-refused-and-unreadable-are-three-answers).

use timber_seams::{
    AppliedBy, CredentialName, Digest, Given, Installation, OutputSetting, Seam, SeamError,
    SeamResult, Secret, Source, Target, Verified,
};

use std::collections::BTreeMap;

use crate::{not_applicable, ok, Rig, Scenario};

pub const GROUP: &str = "target";

/// A target, made new for each scenario.
pub trait TargetRig: Rig {
    fn target(&self) -> &dyn Target;

    /// The version at `digest`, verified as the core hands it to a target
    /// after its verify (a-reconciler-verifies-before-every-apply).
    fn verified(&self, digest: &Digest) -> Verified;

    /// An installation whose channel names `head`, or nothing. A target
    /// that is pushed to is handed the head at desired, and its rig may
    /// leave `head` unread.
    fn installation(&self, head: Option<&Digest>) -> Installation;

    /// An installation whose state cannot be read, and the reason the
    /// target gives.
    fn unreadable_installation(&self) -> (Installation, String);

    /// Whether the target holds a marker of the digest it applied, as the
    /// profile declares; yes by default. A target that can hold none, a
    /// Nix binary cache, answers current and report unread with the
    /// reason, and the group runs "applied where no marker is held" in
    /// place of "converged and reported".
    fn holds_marker(&self) -> bool {
        true
    }

    /// An installation whose settings hold the target's own table and one
    /// key more, which the target does not read, and that key
    /// (timber-keeps-no-credential).
    fn foreign_settings(&self) -> (Installation, String);

    /// An installation, and each of its settings that names outputs as its
    /// target must answer it, in order by key; none where no setting of
    /// the target names an output.
    fn output_settings(&self) -> (Installation, Vec<OutputSetting>);

    /// Each credential the target answers for `installation`, with a value
    /// of the rig's own, as the core hands them to current, apply and
    /// report; none by default, for a target whose installations name
    /// none (timber-gets-each-credential-through-secretspec).
    fn given(&self, _installation: &Installation) -> Given {
        Given::none()
    }

    /// Each credential that the target's tool was handed by the
    /// operations asked so far, by its name; `None` by default, for a rig
    /// that cannot see what the tool is handed.
    fn handed(&self) -> Option<BTreeMap<CredentialName, Secret>> {
        None
    }

    /// The one CI service that gives the target's credentials to the
    /// installations it runs; none by default, for a target whose
    /// credentials are always keys.
    fn credentials_given_by(&self) -> Option<String> {
        None
    }
}

pub fn scenarios() -> Vec<Scenario<dyn TargetRig>> {
    vec![
        Scenario {
            name: "what an installation should run",
            plays: None,
            cites: &[31, 40, 88],
            run: what_an_installation_should_run,
        },
        Scenario {
            name: "an installation that cannot be read",
            plays: None,
            cites: &[58, 89],
            run: an_installation_that_cannot_be_read,
        },
        Scenario {
            name: "converged and reported",
            plays: None,
            cites: &[43, 90, 91],
            run: converged_and_reported,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "applied where no marker is held",
            plays: None,
            cites: &[89, 91, 119],
            run: applied_where_no_marker_is_held,
        },
        Scenario {
            name: "a table with a key the target does not read",
            plays: None,
            cites: &[45, 58],
            run: a_table_with_a_key_the_target_does_not_read,
        },
        Scenario {
            name: "handed the credentials it answered",
            plays: None,
            cites: &[45],
            run: handed_the_credentials_it_answered,
        },
        Scenario {
            name: "the settings that name outputs",
            plays: None,
            cites: &[45, 58],
            run: the_settings_that_name_outputs,
        },
        Scenario {
            name: "who gives the credentials",
            plays: None,
            cites: &[45],
            run: who_gives_the_credentials,
        },
        Scenario {
            name: "the settings that the target is handed",
            plays: None,
            cites: &[45],
            run: the_settings_that_the_target_is_handed,
        },
    ]
}

fn index(n: u8) -> Digest {
    Digest::of(&[b'i', n])
}

fn what_an_installation_should_run(rig: &dyn TargetRig) {
    let target = rig.target();
    let head = index(1);
    let following = rig.installation(Some(&head));
    let empty = rig.installation(None);
    assert_eq!(
        ok(
            target.desired(&following, &|| Ok(head.clone())),
            "desired of a channel with a head"
        ),
        head,
        "the installation should run another digest than its channel's head"
    );
    let none = || {
        Err(SeamError::absent(
            &Source::new(Seam::DriveStore, "the suite"),
            format!("the head of channel {}", empty.channel),
        ))
    };
    match target.desired(&empty, &none) {
        Err(SeamError::Absent(_)) => {}
        other => panic!("desired of an empty channel answered {other:?}, not empty"),
    }
}

fn an_installation_that_cannot_be_read(rig: &dyn TargetRig) {
    let (installation, reason) = rig.unreadable_installation();
    match rig
        .target()
        .current(&installation, &rig.given(&installation))
    {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{u:?}");
            assert_eq!(
                u.said.as_deref(),
                Some(reason.as_str()),
                "current did not carry the reason"
            );
        }
        other => panic!("current of an installation that cannot be read answered {other:?}"),
    }
}

fn converged_and_reported(rig: &dyn TargetRig) {
    if !rig.holds_marker() {
        not_applicable(
            "the target holds no marker of what it applied, so what an installation runs is \
             unread, and the group runs \"applied where no marker is held\" in its stead (119)",
        );
    }
    let target = rig.target();
    let head = index(2);
    let installation = rig.installation(Some(&head));
    ok(
        target.apply(
            &installation,
            &rig.verified(&head),
            &rig.given(&installation),
        ),
        "apply",
    );
    assert_eq!(
        ok(
            target.current(&installation, &rig.given(&installation)),
            "current"
        ),
        head,
        "the installation runs another digest than it converged on"
    );
    let running = ok(
        target.report(&installation, &rig.given(&installation)),
        "report",
    );
    assert_eq!(
        running.digest, head,
        "the report names another digest: {running:?}"
    );
    assert!(
        !running.converged_at.is_empty(),
        "the report says no time it converged: {running:?}"
    );
}

/// The reason `answer` gives for what it could not read, where it is
/// unreadable from the target and names no `applied`; else a panic naming
/// what it answered.
fn unread<T: std::fmt::Debug>(answer: SeamResult<T>, asked: &str, applied: &Digest) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{asked}: {u:?}");
            let said = u
                .said
                .clone()
                .unwrap_or_else(|| panic!("{asked} gave no reason it was unread: {u:?}"));
            assert!(!said.trim().is_empty(), "{asked} gave no reason: {u:?}");
            assert!(
                !u.what.contains(applied.as_str()) && !said.contains(applied.as_str()),
                "{asked} named the digest applied: {u:?}"
            );
            said
        }
        other => panic!("{asked} of a target that holds no marker answered {other:?}"),
    }
}

fn applied_where_no_marker_is_held(rig: &dyn TargetRig) {
    if rig.holds_marker() {
        not_applicable(
            "the target holds a marker of what it applied, so the group runs \"converged and \
             reported\" in its stead (119)",
        );
    }
    let target = rig.target();
    let version = rig.verified(&index(3));
    let applied = version.index().clone();
    let installation = rig.installation(Some(&applied));
    ok(
        target.apply(&installation, &version, &rig.given(&installation)),
        "apply",
    );
    unread(
        target.current(&installation, &rig.given(&installation)),
        "current",
        &applied,
    );
    unread(
        target.report(&installation, &rig.given(&installation)),
        "report",
        &applied,
    );
}

fn handed_the_credentials_it_answered(rig: &dyn TargetRig) {
    let target = rig.target();
    let version = rig.verified(&index(5));
    let installation = rig.installation(Some(version.index()));
    let given = rig.given(&installation);
    let names: Vec<CredentialName> = given.names().cloned().collect();
    if names.is_empty() {
        not_applicable("the target's installations name no credential (45)");
    }
    assert_eq!(
        ok(target.credentials(&installation), "credentials"),
        names,
        "the target answers other credentials than its installation names"
    );
    ok(target.apply(&installation, &version, &given), "apply");
    let Some(handed) = rig.handed() else {
        not_applicable("the rig cannot see what the target's tool is handed (45)")
    };
    let answered: BTreeMap<CredentialName, Secret> = names
        .into_iter()
        .filter_map(|name| Some((name.clone(), given.secret(&name)?.clone())))
        .collect();
    assert!(
        handed == answered,
        "the target's tool was handed {:?}, and the target answered {:?}, or a value is not the \
         one the target was handed",
        handed.keys(),
        answered.keys()
    );
}

fn a_table_with_a_key_the_target_does_not_read(rig: &dyn TargetRig) {
    let target = rig.target();
    let version = rig.verified(&index(4));
    let applied = version.index().clone();
    let (foreign, key) = rig.foreign_settings();
    let names_it = |answer: SeamResult<()>, asked: &str| match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{asked}: {u:?}");
            assert!(u.what.contains(&key), "{asked} did not name {key}: {u:?}");
        }
        other => panic!("{asked} of a table holding {key} answered {other:?}, not unreadable"),
    };
    names_it(
        target.desired(&foreign, &|| Ok(applied.clone())).map(drop),
        "desired",
    );
    names_it(
        target.current(&foreign, &Given::none()).map(drop),
        "current",
    );
    names_it(target.apply(&foreign, &version, &Given::none()), "apply");
    if rig.holds_marker() {
        let mut own = foreign.clone();
        own.settings
            .as_object_mut()
            .unwrap_or_else(|| panic!("the settings are no table: {}", foreign.settings))
            .remove(&key);
        assert_ne!(
            target.current(&own, &rig.given(&own)),
            Ok(applied),
            "the installation runs what an apply refused for {key}"
        );
    }
}

fn the_settings_that_name_outputs(rig: &dyn TargetRig) {
    let target = rig.target();
    let (installation, declared) = rig.output_settings();
    assert_eq!(
        ok(target.outputs(&installation), "outputs"),
        declared,
        "the target answers other settings than its rig declares name outputs"
    );
    let (foreign, key) = rig.foreign_settings();
    match target.outputs(&foreign) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Target, "{u:?}");
            assert!(u.what.contains(&key), "outputs did not name {key}: {u:?}");
        }
        other => panic!("outputs of a table holding {key} answered {other:?}, not unreadable"),
    }
}

/// A table is given back as written where nothing runs its installation and
/// where a kind, a schedule or a preview does; and where a CI service does, each key that
/// is written is there as written.
fn the_settings_that_the_target_is_handed(rig: &dyn TargetRig) {
    let service = rig.credentials_given_by();
    let name = service.unwrap_or_else(|| "builds".into());
    let written = rig.installation(None).settings;
    for table in [written, serde_json::json!({})] {
        let handed = |runs: Option<AppliedBy>| {
            let handed = rig.target().settings_handed(&table, runs.as_ref());
            ok(handed, "settings_handed")
        };
        for runs in [
            None,
            Some(AppliedBy::Kind(name.clone())),
            Some(AppliedBy::Schedule(name.clone())),
            Some(AppliedBy::Preview(name.clone())),
        ] {
            assert_eq!(handed(runs.clone()), table, "run by {runs:?}");
        }
        let in_ci = handed(Some(AppliedBy::Ci(name.clone())));
        for (key, value) in table.as_object().into_iter().flatten() {
            assert_eq!(in_ci.get(key), Some(value), "{key} is not as written");
        }
    }
}

/// The CI service that the rig names gives the credentials, and no other
/// service, no kind, no schedule and no preview does, one of the same name among them;
/// where the rig names none, nothing that runs an installation gives them.
fn who_gives_the_credentials(rig: &dyn TargetRig) {
    let gives = |runs: AppliedBy| {
        ok(
            rig.target().run_gives_credentials(&runs),
            "run_gives_credentials",
        )
    };
    let service = rig.credentials_given_by();
    let name = service.clone().unwrap_or_else(|| "builds".into());
    assert_eq!(
        gives(AppliedBy::Ci(name.clone())),
        service.is_some(),
        "whether the CI service {name} gives the credentials"
    );
    for runs in [
        AppliedBy::Ci(format!("another-{name}")),
        AppliedBy::Kind(name.clone()),
        AppliedBy::Schedule(name.clone()),
        AppliedBy::Preview(name),
    ] {
        assert!(!gives(runs.clone()), "{runs:?} gives the credentials");
    }
}
