//! The site's cases of a version's proof, `cases.json`, each checked by
//! `timber verify --proof` as its reader gives it: what `timber` says of a
//! case is what the command answers, so whoever tests a deploy tool by them
//! can trust it. A case that a workflow signed is told under the root kept
//! beside it, which the command itself takes from nobody.

use std::path::{Path, PathBuf};

use clap::Parser as _;
use serde_json::Value;
use timber_command::commands::verify::proof;
use timber_command::{Cli, Command};
use timber_verify::profiles::signer::workflow::Root;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/public/examples/version-proof/cases")
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// What the command answers for `case` as `reader` gives it, with its exit.
fn answered(reader: &Value, case: &Value) -> (String, i32) {
    let channel = format!("channel:{}", text(&reader["channel"]));
    let mut args = vec![
        "timber",
        "verify",
        "--json",
        "--proof",
        text(&case["proof"]),
        "--policy-file",
        text(&case["policy"]),
        "--policy",
        &channel,
        "--repository",
        text(&reader["repository"]),
        "--component",
        text(&reader["component"]),
        "--branch",
        text(&case["branch"]),
    ];
    match case["from"].as_str() {
        Some(from) => args.extend(["--from", from]),
        None => args.push("--first"),
    }
    let cli = Cli::try_parse_from(args).unwrap();
    let Command::Verify(args) = &cli.command else {
        unreachable!("a verify was parsed");
    };
    let root = match case["sigstore"].as_str() {
        Some(file) => {
            let root = std::fs::read_to_string(folder().join(file)).unwrap();
            let root = sigstore_trust_root::TrustedRoot::from_json(&root).unwrap();
            Root::new(root, "the case's root")
        }
        None => Root::public_good(),
    };
    let mut out = Vec::new();
    let code = proof::run(args, &folder(), &root, &mut out);
    let answer: Value = serde_json::from_slice(&out).unwrap();
    if !case["move"].is_null() {
        assert_eq!(answer["value"]["move"], case["move"], "{}", case["case"]);
    }
    if !case["not_checked"].is_null() {
        let told = answer["value"]["not_checked"].as_array().unwrap();
        let kinds: Value = told.iter().map(|what| what["kind"].clone()).collect();
        assert_eq!(kinds, case["not_checked"], "{}", case["case"]);
    }
    // A proof that is refused whole judges no move.
    let told = answer["value"]["last"]["answer"].as_str();
    let told = told
        .unwrap_or_else(|| text(&answer["error"]["kind"]))
        .to_string();
    (told, code)
}

#[test]
fn proof_cases_are_answered_as_they_say() {
    let cases = std::fs::read(folder().join("cases.json")).unwrap();
    let cases: Value = serde_json::from_slice(&cases).unwrap();
    let mut told: Vec<&str> = Vec::new();
    for case in cases["cases"].as_array().unwrap() {
        let says = text(&case["timber"]);
        let exit = match says {
            "counts" => 0,
            "unreadable" => 3,
            _ => 1,
        };
        let answer = answered(&cases["reader"], case);
        assert_eq!(answer, (says.to_string(), exit), "{}", case["case"]);
        told.push(says);
    }
    told.sort_unstable();
    told.dedup();
    assert_eq!(told, ["counts", "not_checked", "refused", "unreadable"]);
}

/// The kept root is a stand-in's, so under the public one the same proof does
/// not count.
#[test]
fn proof_cases_root_is_trusted_by_nobody_else() {
    let cases = std::fs::read(folder().join("cases.json")).unwrap();
    let mut cases: Value = serde_json::from_slice(&cases).unwrap();
    let reader = cases["reader"].clone();
    let signed = cases["cases"].as_array_mut().unwrap();
    let signed = signed
        .iter_mut()
        .find(|case| case["case"] == "signed-by-a-workflow");
    let case = signed.unwrap();
    case["sigstore"] = Value::Null;
    case["not_checked"] = serde_json::json!([]);
    assert_eq!(answered(&reader, case), ("refused".into(), 1));
}
