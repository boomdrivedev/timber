//! The example channels under `tests/channels/<case>/`: each the anchors
//! and records of one followed channel, `records.json`, the Sigstore
//! trusted root `sigstore.json`, the moment `at` and the answer
//! `answer.json`. Each case is replayed through `module::moves`, and its
//! text compared with `answer.json`. The binary crate's test program
//! `profiles` writes them, `followed_channels`, since its stand-in of a
//! Sigstore instance signs each record.

use std::fs;
use std::path::{Path, PathBuf};

use crate::exports::first_difference;

/// Each case's folder, in the order of its name.
fn cases() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/channels");
    let mut cases: Vec<PathBuf> = fs::read_dir(folder)
        .expect("the example channels are there")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    cases.sort();
    cases
}

#[test]
fn each_example_channel_answers_as_written() {
    let cases = cases();
    assert!(!cases.is_empty(), "no example channel");
    let mut differ = Vec::new();
    for case in &cases {
        let name = case.file_name().unwrap().to_string_lossy();
        let text = |file: &str| fs::read_to_string(case.join(file)).unwrap();
        let answer = timber_verify::module::moves(
            &text("records.json"),
            &text("sigstore.json"),
            text("at").trim_end(),
        );
        if let Some(line) = first_difference(&answer, &text("answer.json")) {
            differ.push(format!("{name}: {line}"));
        }
    }
    assert!(
        differ.is_empty(),
        "each answer is not its example's:\n{}",
        differ.join("\n")
    );
}

/// The examples' records are of a stand-in instance, so none counts under
/// the public-good one, which an empty `sigstore` names.
#[test]
fn no_example_counts_under_the_public_good_instance() {
    for case in cases() {
        let records = fs::read_to_string(case.join("records.json")).unwrap();
        let answer = timber_verify::module::moves(&records, "", "2026-12-22T00:00:00Z");
        let answer: serde_json::Value = serde_json::from_str(&answer).unwrap();
        let why = &answer["refused"]["why"]["record_signer"]["record"];
        assert!(why.is_string(), "{}: {answer}", case.display());
    }
}
