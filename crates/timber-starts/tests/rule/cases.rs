//! The one table of the rule's cases. A row is a case's name, which says
//! what holds, and the events with what the rule answers after them. Each row
//! also holds which starts, begins, ends, lapses and asks count: all of them
//! but the `void` ones.
//!
//! Each case stands as a file of `tests/cases` too, which bun replays against
//! the WebAssembly module (`files.rs`).

use serde_json::{json, Value};
use timber_starts::Why;
use timber_verify::events;

use crate::given::*;

/// main's policy of staging on `beta`.
fn staging() -> Given {
    policy(&[("staging", "beta")])
}

/// The first example of the published form of `name`.
fn example(name: &'static str) -> Given {
    let bare = name.trim_start_matches("v1.");
    let (_, form) = events::v1::SCHEMA
        .files
        .iter()
        .find(|(event, _)| *event == bare)
        .unwrap();
    let form: Value = serde_json::from_str(form).unwrap();
    no_fact(name, form["examples"][0].clone())
}

macro_rules! cases {
    ($($name:ident => [$($case:expr),+ $(,)?];)+) => {
        /// What each case asks of the rule and what it answers, by its name.
        mod asked {
            use super::*;
            $(pub fn $name() -> Vec<Asked> {
                let mut asked = Vec::new();
                $(asked.extend($case.asked());)+
                asked
            })+
        }

        /// Every case by its name, with what its file holds.
        pub fn all() -> Vec<(&'static str, Vec<Asked>)> {
            vec![$((stringify!($name), asked::$name())),+]
        }

        $(#[test] fn $name() {
            crate::files::hold(stringify!($name), &asked::$name());
        })+
    };
}

cases! {
    // The rule answers from the events and the time.

    events_that_hold_no_fact_change_no_answer => [
        given([
            staging(),
            example("v1.Published"),
            example("v1.Refused"),
            example("v1.PolicySigned"),
            moves("beta", "A"),
            example("v1.PolicyLanded"),
            example("v1.SignedPolicyOffered"),
            example("v1.RunCarried"),
        ])
        .at("10:00", starts("A", 1, "10:15")),
    ];

    a_policy_of_another_branch_governs_nothing => [
        given([staging(), moves("beta", "A"), policy_of_a_bolt(&[("production", "beta")])])
            .at("10:00", starts("A", 1, "10:15")),
        given([staging(), moves("beta", "A"), policy_of_a_bolt(&[("production", "beta")])])
            .of("production", "beta")
            .at("10:00", nothing(Why::NotDeclared)),
    ];

    // An event that the rule does not know, as the module takes it.

    an_unknown_event_stops_the_rule_just_before_it => [
        given([staging(), moves("beta", "A"), unknown(), moves("beta", "B")])
            .stops("10:00", 2, "v2.ApplyHeld"),
        given([
            staging(),
            moves("beta", "A"),
            start(1, "A", 1, "10:00", "10:15"),
            unknown().skippable(false),
        ])
        .stops("10:05", 3, "v2.ApplyHeld"),
    ];

    an_unknown_event_that_is_marked_skippable_is_left_out => [
        given([staging(), unknown().skippable(true), moves("beta", "A")])
            .leaves_out("10:00", 1, "v2.ApplyHeld", starts("A", 1, "10:15")),
    ];

    an_event_that_lacks_a_field_stops_the_rule_whatever_its_mark => [
        given([staging(), no_fact("v1.Promoted", json!({ "repository": "acme/app" }))])
            .stops("10:00", 1, "v1.Promoted"),
        given([
            staging(),
            no_fact("v1.Promoted", json!({ "repository": "acme/app" })).skippable(true),
        ])
        .stops("10:00", 1, "v1.Promoted"),
    ];

    what_does_not_read_is_an_answer => [
        unreadable("", "EOF while parsing"),
        unreadable("[]", "invalid length 0"),
        unreadable("{}", "missing field `subject`"),
        unreadable(
            r#"{"subject":{"repository":"acme/app","branch":"main","component":"app","installation":"staging","channel":"beta"},"events":[],"taken":{},"now":"yesterday"}"#,
            "now",
        ),
        unreadable(
            r#"{"subject":{"repository":"acme/app","branch":"main","component":"app","installation":"staging","channel":"beta"},"events":[],"taken":{"run-1":"yesterday"},"now":"2026-12-07T10:00:00Z"}"#,
            "run-1",
        ),
        unreadable(
            r#"{"subject":{"repository":"acme/app","branch":"main","component":"app","installation":"staging","channel":"beta"},"events":[],"taken":{},"now":"2026-12-07T10:00:00Z","clock":"mine"}"#,
            "unknown field `clock`",
        ),
    ];

    // An installation wants a start of its channel's version.

    an_installation_starts_on_a_version_that_it_does_not_run => [
        given([policy(&[("production", "stable")]), moves("stable", "A")])
            .of("production", "stable")
            .at("10:00", starts("A", 1, "10:15")),
        given([staging(), moves("beta", "A"), reports("A"), moves("beta", "B")])
            .at("10:00", starts("B", 1, "10:15")),
    ];

    an_installation_that_runs_its_channels_version_starts_nothing => [
        given([staging(), reports("A"), moves("beta", "A")])
            .at("10:00", nothing(Why::RunsItsVersion)),
    ];

    an_installation_starts_whatever_runs_its_apply => [
        bindings("kind").at("10:00", starts("A", 1, "10:15")),
        bindings("scheduled").at("10:00", starts("A", 1, "10:15")),
        bindings("unbound").at("10:00", starts("A", 1, "10:15")),
        bindings("retired").at("10:00", nothing(Why::NotDeclared)),
        bindings("quiet").of("quiet", "nightly").at("10:00", nothing(Why::NoVersion)),
    ];

    a_move_back_to_an_earlier_version_starts_it => [
        given([
            staging(),
            moves("beta", "B"),
            moves("beta", "C"),
            reports("C"),
            moves("beta", "B"),
        ])
        .at("10:00", starts("B", 1, "10:15")),
    ];

    the_last_promotion_names_the_channels_version => [
        given([staging(), moves("beta", "A"), moves("beta", "B"), moves("beta", "A")])
            .at("10:00", starts("A", 1, "10:15")),
    ];

    a_newer_policy_stands_in_place_of_the_older => [
        replaced_policy().at("10:00", starts("A", 1, "10:15")),
        replaced_policy().of("production", "stable").at("10:00", nothing(Why::NotDeclared)),
    ];

    gates_waits_addresses_and_agents_rules_change_no_answer => [
        given([full_policy(), moves("beta", "A")]).at("10:00", starts("A", 1, "10:15")),
    ];

    the_last_report_says_what_an_installation_runs => [
        given([staging(), moves("beta", "B"), reports("A"), reports("B")])
            .at("10:00", nothing(Why::RunsItsVersion)),
    ];

    a_report_of_the_channels_version_leaves_nothing_to_start => [
        given([
            staging(),
            reports("A"),
            moves("beta", "C"),
            start(1, "C", 1, "10:00", "10:15"),
            reports("C"),
        ])
        .at("10:05", nothing(Why::RunsItsVersion)),
    ];

    a_report_ends_no_start => [
        given([
            staging(),
            reports("A"),
            moves("beta", "C"),
            start(1, "C", 1, "10:00", "10:15"),
            reports("B"),
        ])
        .at("10:05", nothing(Why::RunNotBegun))
        .out(1, "10:15"),
    ];

    an_installation_that_left_the_policy_starts_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            policy(&[("production", "stable")]),
        ])
        .at("10:15", nothing(Why::NotDeclared)),
    ];

    a_closed_channel_starts_nothing_until_it_moves_again => [
        given([
            policy(&[("staging", "alpha/*")]),
            moves("alpha/a", "A"),
            start(1, "A", 1, "10:00", "10:15").with("channel", json!("alpha/a")),
            closes("alpha/a"),
        ])
        .of("staging", "alpha/a")
        .at("10:15", nothing(Why::ChannelClosed)),
        given([
            policy(&[("staging", "alpha/*")]),
            moves("alpha/a", "A"),
            reports_on("staging", "alpha/a", "A"),
            closes("alpha/a"),
            moves("alpha/a", "A"),
        ])
        .of("staging", "alpha/a")
        .at("10:15", starts("A", 1, "10:30")),
    ];

    // Each channel of a pattern has its own start.

    each_channel_of_a_pattern_has_its_own_start_and_run => [
        given([
            policy(&[("staging", "alpha/*")]),
            moves("alpha/a", "A"),
            moves("alpha/b", "B"),
            start(1, "A", 1, "10:00", "10:15").with("channel", json!("alpha/a")),
            void(start(2, "B", 1, "10:00", "10:15")).with("channel", json!("alpha/b")),
            void(begin(2, 2)),
            moves("alpha/b", "C"),
        ])
        .of("staging", "alpha/a")
        .at("10:05", nothing(Why::RunNotBegun))
        .out(1, "10:15"),
        given([
            policy(&[("staging", "alpha/*")]),
            moves("alpha/a", "A"),
            moves("alpha/b", "B"),
            void(start(1, "A", 1, "10:00", "10:15")).with("channel", json!("alpha/a")),
            void(begin(1, 1)),
            start(2, "B", 1, "10:00", "10:15").with("channel", json!("alpha/b")),
            moves("alpha/b", "C"),
        ])
        .of("staging", "alpha/b")
        .at("10:05", starts("C", 1, "10:20").replacing(2)),
    ];

    a_run_on_the_channel_that_an_installation_left_still_holds_it => [
        moved_to_stable().of("staging", "stable").at("10:05", nothing(Why::RunGoesOn)),
        moved_to_stable()
            .at("10:05", nothing(Why::FollowsAnother { channel: "stable".into() })),
    ];

    // One start is out at a time.

    a_start_on_the_channel_that_an_installation_left_is_replaced_at_once => [
        left_for_stable_at("C", [])
            .at("10:05", starts("C", 1, "10:20").replacing(1)),
        left_for_stable_at("B", [])
            .at("10:05", starts("B", 1, "10:20").replacing(1)),
        left_for_stable_at("B", [
            start(2, "B", 1, "10:05", "10:20").with("channel", json!("stable")).replacing(1),
            void(begin(1, 1)),
        ])
        .at("10:10", nothing(Why::RunNotBegun))
        .out(2, "10:20"),
    ];

    a_policy_read_while_a_start_is_out_makes_no_second => [
        given([
            staging(),
            reports("A"),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            staging(),
        ])
        .at("10:05", nothing(Why::RunNotBegun))
        .out(1, "10:15"),
    ];

    a_move_replaces_a_start_whose_run_has_not_begun => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            lapses(1, None),
            start(2, "B", 2, "10:15", "10:45").replacing(1),
            moves("beta", "C"),
        ])
        .at("10:20", starts("C", 1, "10:35").replacing(2)),
    ];

    a_move_while_a_run_goes_on_starts_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            moves("beta", "C"),
        ])
        .taken(1, "10:05")
        .at("10:10", nothing(Why::RunGoesOn))
        .out(1, "11:05"),
    ];

    // What counts.

    a_start_beside_one_that_is_out_does_not_count => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            void(start(2, "B", 1, "10:01", "10:16")).with("by", json!("command-line")),
            void(begin(1, 2)),
        ])
        .at("10:05", nothing(Why::RunNotBegun))
        .out(1, "10:15"),
    ];

    a_start_that_the_rule_does_not_make_does_not_count => [
        given([
            staging(),
            moves("beta", "B"),
            void(start(4, "A", 1, "10:00", "10:15")),
            start(1, "B", 1, "10:00", "10:15"),
            lapses(1, None),
            void(start(2, "B", 2, "10:14", "10:44")).replacing(1),
            void(start(3, "B", 3, "10:15", "11:15")).replacing(1),
        ])
        .at("10:15", starts("B", 2, "10:45").replacing(1)),
    ];

    a_second_begin_of_one_start_does_not_count => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            void(begin(2, 1)),
        ])
        .taken(1, "10:05")
        .taken(2, "10:06")
        .at("10:10", nothing(Why::RunGoesOn))
        .out(1, "11:05"),
    ];

    an_end_of_a_run_whose_begin_does_not_count_ends_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            void(begin(2, 1)),
            void(ends(2, 1, "refused")),
        ])
        .at("10:10", nothing(Why::RunGoesOn)),
    ];

    a_begin_of_a_start_that_a_move_replaced_does_not_count => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            moves("beta", "C"),
            start(2, "C", 1, "10:05", "10:20").replacing(1),
            void(begin(1, 1)),
        ])
        .at("10:10", nothing(Why::RunNotBegun))
        .out(2, "10:20"),
    ];

    an_event_of_another_installation_than_its_starts_counts_for_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            void(begin(2, 1)).with("installation", json!("production")),
            void(lapses(1, None)).with("installation", json!("production")),
            begin(1, 1),
            void(ends(1, 1, "refused")).with("installation", json!("production")),
        ])
        .at("10:10", nothing(Why::RunGoesOn)),
    ];

    // A start lapses.

    a_start_that_no_run_began_lapses_at_its_waits_end => [
        given([staging(), moves("beta", "B"), start(1, "B", 1, "10:00", "10:15")])
            .at("10:10", nothing(Why::RunNotBegun))
            .out(1, "10:15"),
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            lapses(1, None),
        ])
        .at("10:15", starts("B", 2, "10:45").replacing(1)),
    ];

    a_run_holds_its_start_for_one_hour_after_its_begin_was_taken => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
        ])
        .taken(1, "10:05")
        .at("10:30", nothing(Why::RunGoesOn))
        .out(1, "11:05"),
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            lapses(1, Some(1)),
        ])
        .taken(1, "10:05")
        .at("11:05", starts("B", 2, "11:35").replacing(1)),
    ];

    an_end_after_the_lapse_counts_for_nothing_and_its_report_counts => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            lapses(1, Some(1)),
            void(converged(1, 1, "B")),
        ])
        .at("11:05", starts("B", 2, "11:35").replacing(1)),
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            lapses(1, Some(1)),
            reports("B"),
            void(converged(1, 1, "B")),
        ])
        .at("11:05", nothing(Why::RunsItsVersion)),
    ];

    a_lapse_of_a_start_that_is_over_counts_for_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            ends(1, 1, "refused"),
            void(lapses(1, Some(1))),
        ])
        .at("11:05", nothing(Why::RefusedOrAbsent)),
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            lapses(1, None),
            void(lapses(1, None)),
        ])
        .at("10:15", starts("B", 2, "10:45").replacing(1)),
    ];

    a_lapse_that_does_not_name_the_run_counts_for_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            void(lapses(1, None)),
        ])
        .at("10:15", nothing(Why::RunGoesOn)),
    ];

    // A refused or absent end waits for a new fact.

    a_refused_or_absent_end_is_not_tried_again_when_its_wait_ends => [
        ended("refused", [])
            .at("10:15", nothing(Why::RefusedOrAbsent))
            .at("14:15", nothing(Why::RefusedOrAbsent)),
        ended("absent", [])
            .at("10:15", nothing(Why::RefusedOrAbsent))
            .at("14:15", nothing(Why::RefusedOrAbsent)),
    ];

    a_newer_policy_that_changes_no_entry_starts_nothing => [
        ended("refused", [staging()]).at("10:15", nothing(Why::RefusedOrAbsent)),
        ended("refused", [policy(&[("staging", "beta"), ("production", "stable")])])
            .at("10:15", nothing(Why::RefusedOrAbsent)),
    ];

    a_changed_entry_of_the_installation_or_its_channel_starts_it_again => [
        ended("refused", [policy_with(vec![entry(
            "staging",
            "beta",
            Some(json!({ "kind": "timber/apply" })),
        )])])
        .at("10:10", starts("B", 1, "10:25")),
        ended("refused", [staging().with(
            "channels",
            json!([
                { "component": "app", "channel": "beta", "after": [], "policy": "auto" },
                { "component": "app", "channel": "stable", "after": [] },
            ]),
        )])
        .at("10:10", starts("B", 1, "10:25")),
    ];

    a_policy_that_changed_after_the_runs_begin_is_a_new_fact => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            begin(1, 1),
            policy_with(vec![entry("staging", "beta", None)]),
            ends(1, 1, "refused"),
        ])
        .at("10:10", starts("B", 1, "10:25")),
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            policy_with(vec![entry("staging", "beta", None)]),
            begin(1, 1),
            ends(1, 1, "refused"),
        ])
        .at("10:10", nothing(Why::RefusedOrAbsent)),
    ];

    an_end_on_the_channel_that_an_installation_left_holds_back_no_start => [
        left_for_stable_at("B", [begin(1, 1), ends(1, 1, "refused")])
            .at("10:10", starts("B", 1, "10:25")),
        left_for_stable_at("B", [begin(1, 1), ends(1, 1, "absent")])
            .at("10:10", starts("B", 1, "10:25")),
        left_for_stable_at("B", [begin(1, 1), ends(1, 1, "unreadable")])
            .at("10:10", starts("B", 1, "10:25")),
        left_for_stable_at("B", [begin(1, 1), lapses(1, Some(1))])
            .at("10:10", starts("B", 1, "10:25")),
        left_for_stable_at("B", [
            begin(1, 1),
            ends(1, 1, "refused"),
            start(2, "B", 1, "10:10", "10:25").with("channel", json!("stable")),
            begin(2, 2),
            ends(2, 2, "refused"),
        ])
        .at("10:30", nothing(Why::RefusedOrAbsent)),
    ];

    a_refused_version_stays_refused_with_no_new_fact => [
        ended("refused", []).at("23:59", nothing(Why::RefusedOrAbsent)),
    ];

    a_move_after_a_refusal_starts_the_new_version => [
        ended("refused", [moves("beta", "C")]).at("10:10", starts("C", 1, "10:25")),
    ];

    an_ask_after_a_refusal_starts_the_version_again => [
        ended("refused", [ask(1, 1)]).at("10:10", starts("B", 1, "10:25").carrying(1)),
    ];

    // An unreadable end or a lapse is tried again on a longer wait.

    an_unreadable_end_is_tried_again_when_its_wait_ends => [
        ended("unreadable", [])
            .at("10:10", waits("10:15"))
            .at("10:15", starts("B", 2, "10:45").replacing(1)),
    ];

    each_try_waits_twice_as_long_and_never_more_than_four_hours => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            lapses(1, None),
            start(2, "B", 2, "10:15", "10:45").replacing(1),
            lapses(2, None),
            start(3, "B", 3, "10:45", "11:45").replacing(2),
            lapses(3, None),
            start(4, "B", 4, "11:45", "13:45").replacing(3),
            lapses(4, None),
            start(5, "B", 5, "13:45", "17:45").replacing(4),
            lapses(5, None),
            start(6, "B", 6, "17:45", "21:45").replacing(5),
        ])
        .at("21:44", nothing(Why::RunNotBegun))
        .out(6, "21:45"),
    ];

    an_ask_while_it_waits_starts_it_at_once => [
        ended("unreadable", [ask(1, 1)]).at("10:10", starts("B", 1, "10:25").carrying(1)),
    ];

    a_move_while_it_waits_starts_the_new_version_at_once => [
        ended("unreadable", [moves("beta", "C")]).at("10:10", starts("C", 1, "10:25")),
    ];

    // Which asks count.

    an_ask_for_a_start_that_is_out_counts_for_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            void(ask(1, 1)),
        ])
        .at("10:10", nothing(Why::RunNotBegun)),
    ];

    an_ask_for_an_older_start_counts_for_nothing => [
        given([
            staging(),
            moves("beta", "B"),
            start(1, "B", 1, "10:00", "10:15"),
            lapses(1, None),
            start(2, "B", 2, "10:15", "10:45").replacing(1),
            lapses(2, None),
            void(ask(1, 1)),
        ])
        .at("10:20", waits("10:45")),
    ];

    an_ask_after_a_converged_end_starts_the_version_again => [
        asked_after_converging([]).at("10:10", starts("B", 1, "10:25").carrying(1)),
        asked_after_converging([
            start(2, "B", 1, "10:10", "10:25").asked(1),
            begin(2, 2),
            ends(2, 2, "unreadable"),
        ])
        .at("10:25", starts("B", 2, "10:55").replacing(2)),
        asked_after_converging([
            start(2, "B", 1, "10:10", "10:25").asked(1),
            begin(2, 2),
            reports("B"),
            converged(2, 2, "B"),
        ])
        .at("10:25", nothing(Why::RunsItsVersion)),
    ];

    a_second_ask_for_one_start_counts_for_nothing => [
        ended("refused", [ask(1, 1), void(ask(2, 1))])
            .at("10:10", starts("B", 1, "10:25").carrying(1)),
        ended("refused", [
            ask(1, 1),
            start(2, "B", 1, "10:10", "10:25").asked(1),
            void(ask(2, 1)),
        ])
        .at("10:12", nothing(Why::RunNotBegun)),
    ];

    an_ask_at_a_computer_counts_as_a_members_does => [
        ended("refused", [ask(1, 1).with("member", Value::Null)])
            .at("10:10", starts("B", 1, "10:25").carrying(1)),
    ];

    an_ask_counts_for_nothing_where_no_start_is_held => [
        // Its deploys came before timber recorded a start.
        reported_with_no_start([]).at("10:10", nothing(Why::RunsItsVersion)),
        reported_with_no_start([void(ask(1, 1))]).at("10:10", nothing(Why::RunsItsVersion)),
        // Its own id is the id of no start.
        reported_with_no_start([void(ask(1, 1).with("start", json!(ask_id(1))))])
            .at("10:10", nothing(Why::RunsItsVersion)),
    ];
}

/// Each event that the pinned set holds is one that the crate knows, so an
/// event that the set gains fails here until the rule reads it or says that it
/// holds no fact.
#[test]
fn each_published_event_reads() {
    for name in events::NAMES {
        example(name).event();
    }
}

/// An event of a name that the crate does not know, or one that lacks a
/// field, is not passed over.
#[test]
fn an_event_that_the_rule_cannot_read_is_refused_by_its_name() {
    for (name, args) in [
        ("v2.ApplyStarted", json!({})),
        ("v1.Promoted", json!({ "repository": "acme/app" })),
    ] {
        assert_eq!(
            timber_starts::Event::read(name, &args).unwrap_err().name,
            name
        );
    }
}

/// `beta` at A, a policy of an installation for each binding, and an older
/// one of `retired`, asked of `installation`.
fn bindings(installation: &str) -> Case {
    given([
        policy(&[("retired", "beta")]),
        policy_with(vec![
            entry("quiet", "nightly", None),
            entry("kind", "beta", Some(json!({ "kind": "timber/apply" }))),
            entry("scheduled", "beta", Some(json!({ "schedule": "dagu" }))),
            entry("unbound", "beta", None),
        ]),
        moves("beta", "A"),
    ])
    .of(installation, "beta")
}

/// A policy of staging and production, a newer one of staging alone, and
/// both channels at A.
fn replaced_policy() -> Case {
    given([
        policy(&[("staging", "beta"), ("production", "stable")]),
        staging(),
        moves("beta", "A"),
        moves("stable", "A"),
    ])
}

/// staging's policy with an address, rules for agents' acts, a gate that
/// requires a suite and a soak, and a change of approvers that waits.
fn full_policy() -> Given {
    let mut installation = entry("staging", "beta", Some(json!({ "ci": "github-actions" })));
    installation["address"] = json!("https://staging.acme.example");
    installation["agents"] =
        json!({ "policy": "manual", "approvers": ["@release"], "access": "1h" });
    policy_with(vec![installation])
        .with(
            "channels",
            json!([
                {
                    "component": "app",
                    "channel": "beta",
                    "after": [],
                    "policy": "manual",
                    "require": [
                        { "kind": "test", "suite": "e2e", "signers": ["qa"] },
                        {
                            "kind": "report",
                            "installation": "preview",
                            "soak_time": "48h",
                            "signers": ["deployer"],
                        },
                    ],
                    "approvers": ["@release"],
                },
                { "component": "app", "channel": "stable", "after": [] },
            ]),
        )
        .with(
            "waits",
            json!([{
                "component": "app",
                "channel": "stable",
                "counted": "4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c",
                "changes": [{ "key": ["channels", "stable", "approvers"], "to": ["@ops"] }],
                "may_sign": ["@release"],
            }]),
        )
}

/// staging leaves `beta` for `stable` while a run of its start on `beta`
/// goes on.
fn moved_to_stable() -> Case {
    given([
        staging(),
        moves("beta", "B"),
        moves("stable", "C"),
        start(1, "B", 1, "10:00", "10:15"),
        begin(1, 1),
        policy(&[("staging", "stable")]),
    ])
}

/// staging leaves `beta` for `stable`, which names `letter`, while its start
/// of B on `beta` is out and no run of it began, and then `more`. Asked of
/// staging on `stable`.
fn left_for_stable_at<const N: usize>(letter: &str, more: [Given; N]) -> Case {
    given([
        staging(),
        moves("beta", "B"),
        moves("stable", letter),
        start(1, "B", 1, "10:00", "10:15"),
        policy(&[("staging", "stable")]),
    ])
    .then(more)
    .of("staging", "stable")
}

/// staging's start of B at try 1 from 10:00, whose run ended `answer`, and
/// then `more`.
fn ended<const N: usize>(answer: &str, more: [Given; N]) -> Case {
    given([
        staging(),
        moves("beta", "B"),
        start(1, "B", 1, "10:00", "10:15"),
        begin(1, 1),
        ends(1, 1, answer),
    ])
    .then(more)
}

/// staging runs B by a report, with no start held, and then `more`.
fn reported_with_no_start<const N: usize>(more: [Given; N]) -> Case {
    given([staging(), moves("beta", "B"), reports("B")]).then(more)
}

/// staging's start of B, whose run converged, an ask to try it again, and
/// then `more`.
fn asked_after_converging<const N: usize>(more: [Given; N]) -> Case {
    given([
        staging(),
        moves("beta", "B"),
        start(1, "B", 1, "10:00", "10:15"),
        begin(1, 1),
        reports("B"),
        converged(1, 1, "B"),
        ask(1, 1),
    ])
    .then(more)
}
