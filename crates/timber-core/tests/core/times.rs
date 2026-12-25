//! Each time that an answer of the core prints is text in UTC, in a field
//! whose name ends in `_at`, and what is signed or stored keeps its seconds
//! (a-recorded-time-is-rfc-3339-in-a-field-named-at).

use std::collections::BTreeSet;

use crate::{follow, promotion, render, status, world::World};
use serde_json::{json, Value};
use timber_core::{answer_json, versions, Fate, RunsOn};
use timber_seams::{utc, utc_seconds, InstallationName, Read, Version};

/// The moment the answers here are made about.
const AT: u64 = 1_767_225_600;

/// The name of each time in `json`, once every one is known to be text in
/// UTC and no number large enough to be a moment is left under any name.
fn times(json: &Value) -> BTreeSet<String> {
    fn walk(json: &Value, name: &str, found: &mut BTreeSet<String>) {
        match json {
            Value::Object(members) => members
                .iter()
                .for_each(|(name, member)| walk(member, name, found)),
            Value::Array(items) => items.iter().for_each(|item| walk(item, name, found)),
            Value::Number(number) => assert!(
                number.as_f64().unwrap() < 1e9 && !name.ends_with("_at"),
                "`{name}` is the number {number}"
            ),
            Value::String(text) => {
                let time = utc_seconds(text).is_some();
                assert_eq!(time, name.ends_with("_at"), "`{name}` is {text}");
                if time {
                    found.insert(name.into());
                }
            }
            Value::Null | Value::Bool(_) => {}
        }
    }
    let mut found = BTreeSet::new();
    walk(json, "", &mut found);
    found
}

fn names<const N: usize>(names: [&str; N]) -> BTreeSet<String> {
    names.map(String::from).into()
}

#[test]
fn time_form_of_a_status_is_text_under_each_name() {
    let world = World::new();
    let [_, (newer, index)] = status::running(&world, &["production"]);
    status::reported_converged(
        &world,
        "deployer",
        ("production", &status::stable()),
        (newer.as_str(), &index),
        ("2026-12-05T14:02:11Z", AT + 60),
    );
    let ask = status::ask(&world);
    status::asked(&world, &ask);
    world.fakes.drive_store.unreachable("connection refused");
    let json = serde_json::to_value(status::asked(&world, &ask)).unwrap();
    assert_eq!(json["asked_at"], utc(ask.at), "{json}");
    assert_eq!(
        times(&json),
        names([
            "asked_at",
            "converged_at",
            "moved_at",
            "read_at",
            "reported_at"
        ]),
        "{json}"
    );
}

#[test]
fn time_form_of_a_versions_entry_is_text_under_each_name() {
    let version = Version::new("0.2.0");
    let index = timber_seams::Digest::of(b"an index");
    let entry = json!([
        versions::HeadMoved {
            version: version.clone(),
            index,
            moved_at: AT,
        },
        versions::MoveTo {
            channel: timber_seams::ChannelName::new("next"),
            moved_at: AT,
        },
        RunsOn {
            installation: InstallationName::new("site"),
            converged_at: "2025-12-31T00:00:00Z".into(),
            at: AT,
        },
        Read::Kept {
            at: AT,
            said: "connection refused".into(),
        },
    ]);
    assert_eq!(
        times(&entry),
        names(["converged_at", "moved_at", "read_at", "reported_at"])
    );
}

/// The move a member is asked to sign shows its moment as text, and the
/// claim, whose bytes the statement holds, keeps it in seconds.
#[test]
fn time_form_of_a_move_to_sign_is_text_and_its_claim_keeps_seconds() {
    let promotion::Two { world, .. } = promotion::two();
    let answer = promotion::asked(&world, &promotion::ask(promotion::to("0.1.0")));
    let mut json = answer_json(&answer);
    let value = json["value"].as_object_mut().unwrap();
    let statement = value.remove("statement").unwrap();
    assert_eq!(value["promotion"]["moved_at"], utc(promotion::AT));
    assert!(value["promotion"].get("at").is_none());
    assert_eq!(times(&json), names(["moved_at"]), "{json}");
    let signed: Value = serde_json::from_str(statement["payload"].as_str().unwrap()).unwrap();
    assert!(
        signed
            .to_string()
            .contains(&format!("\"at\":{}", promotion::AT)),
        "{signed}"
    );
    assert!(!signed.to_string().contains("moved_at"), "{signed}");
}

#[test]
fn time_form_of_a_held_follow_is_text_and_its_report_keeps_seconds() {
    let follow::Two { world, second, .. } = follow::two();
    follow::declares(&world, "us");
    follow::declares(&world, "asia");
    follow::after(
        &world,
        "eu",
        &["us", "asia"],
        follow::bound(vec![], &[follow::gate()], &[]),
    );
    follow::move_to(&world, follow::to("0.2.0"), AT);
    let us = follow::report(&world, "deployer", "us", ("0.2.0", &second), AT + 60);
    let json = serde_json::to_value(follow::followed(&world, AT + 60).unwrap()).unwrap();
    let report = &json["channels"][0]["value"]["reports"][0]["value"]["report"];
    assert_eq!(report["reported_at"], utc(AT + 60), "{json}");
    assert_eq!(times(&json), names(["converged_at", "reported_at"]));
    assert_eq!(json!(us.report)["at"], AT + 60, "the claim's body moved");
}

#[test]
fn time_form_of_a_prune_is_text_under_each_name() {
    let kept = Fate::Kept {
        pushed: AT,
        until: AT + 30 * 86_400,
    };
    assert_eq!(
        json!(kept),
        json!({
            "fate": "kept",
            "pushed_at": "2026-01-01T00:00:00Z",
            "expires_at": "2026-01-31T00:00:00Z",
        })
    );
    for (fate, pushed_at) in [
        (Fate::Removed { pushed: Some(AT) }, json!(utc(AT))),
        (Fate::Removed { pushed: None }, Value::Null),
        (Fate::GoneAlready { pushed: Some(AT) }, json!(utc(AT))),
    ] {
        assert_eq!(json!(fate)["pushed_at"], pushed_at);
        times(&json!(fate));
    }
}

/// A layout's answer shows when it was rendered as text and why it was
/// kept in the one form of an error, and the host's record of it keeps
/// its seconds.
#[test]
fn time_form_of_a_render_is_text_and_its_record_keeps_seconds() {
    let (refreshed, kept) = render::refreshed_then_kept(&render::Checkout::new(), AT);
    let (refreshed, kept) = (json!(refreshed), json!(kept));
    let layout = |synced: &Value| synced["layouts"][0]["value"].clone();
    for (synced, holder) in [(&refreshed, "refreshed"), (&kept, "kept")] {
        let layout = layout(synced);
        assert_eq!(layout[holder]["rendered_at"], utc(AT), "{layout}");
        assert_eq!(times(&layout), names(["rendered_at"]), "{layout}");
    }
    let because = &layout(&kept)["kept"]["because"]["error"];
    assert_eq!(because["kind"], "unreadable", "{kept}");
    assert_eq!(because["said"], "the policy file does not parse", "{kept}");

    let record = render::rendered_with_one_of_each(&render::Checkout::new(), AT);
    assert_eq!(record["rendered_at"], AT, "{record}");
}
