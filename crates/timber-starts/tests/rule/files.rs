//! The case files of `tests/cases`: one for each case of the table, named by
//! it, which holds each ask of the case, all that the module is given and what
//! it answers. bun replays every one against the WebAssembly module, so both
//! builds answer alike, and a change of an answer shows in its file.
//!
//! `cargo run -p timber-starts --example write_cases` writes them.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::given::Asked;

/// The folder of the case files.
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases")
}

/// The text of a case's file: a list of its asks, each event and each other
/// field on a line of its own.
pub fn text(asked: &[Asked]) -> String {
    let asked: Vec<String> = asked
        .iter()
        .map(|asked| {
            format!(
                "  {{\n    \"given\": {},\n    \"answer\": {}\n  }}",
                laid_out(&asked.given, 4, 1),
                laid_out(&asked.answer, 4, 2)
            )
        })
        .collect();
    format!("[\n{}\n]\n", asked.join(",\n"))
}

/// `value` where its line stands `indent` in: an object with each member on a
/// line of its own, `depth` levels of objects down, a list of objects with each
/// on one, and any other value on one line.
fn laid_out(value: &Value, indent: usize, depth: usize) -> String {
    let (open, lines, close): (_, Vec<String>, _) = match value {
        Value::Object(members) if depth > 0 => {
            let line = |(key, value): (&String, &Value)| {
                let value = laid_out(value, indent + 2, depth - 1);
                format!("{}: {value}", Value::from(key.as_str()))
            };
            ('{', members.iter().map(line).collect(), '}')
        }
        Value::Array(items) if items.iter().any(Value::is_object) => {
            ('[', items.iter().map(Value::to_string).collect(), ']')
        }
        _ => return value.to_string(),
    };
    let start = format!("\n{}", " ".repeat(indent + 2));
    let lines = lines.join(&format!(",{start}"));
    format!("{open}{start}{lines}\n{}{close}", " ".repeat(indent))
}

/// Holds the file of the case `name` to `asked`.
#[cfg(test)]
pub fn hold(name: &str, asked: &[Asked]) {
    let file = folder().join(format!("{name}.json"));
    let held = std::fs::read_to_string(&file).unwrap_or_default();
    let answered = text(asked);
    if held == answered {
        return;
    }
    let line = held
        .lines()
        .zip(answered.lines())
        .position(|(held, answered)| held != answered)
        .unwrap_or_else(|| held.lines().count().min(answered.lines().count()));
    panic!(
        "tests/cases/{name}.json differs at line {}:\nheld:     {}\nanswered: {}\n\
         write the files again by `cargo run -p timber-starts --example write_cases`, and read \
         what changed",
        line + 1,
        held.lines().nth(line).unwrap_or("(no line)"),
        answered.lines().nth(line).unwrap_or("(no line)"),
    );
}

/// The folder holds the file of each case and no other, so none is of a case
/// that is gone.
#[test]
fn each_case_has_its_file_and_no_other_stands() {
    let mut held: Vec<String> = std::fs::read_dir(folder())
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    held.sort();
    let mut cases: Vec<String> = crate::cases::all()
        .iter()
        .map(|(name, _)| format!("{name}.json"))
        .collect();
    cases.sort();
    assert_eq!(held, cases);
}

/// The files hold an answer of each kind that the module gives, so a change of
/// the form of any shows in one.
#[test]
fn the_files_hold_an_answer_of_each_kind() {
    let mut kinds = std::collections::BTreeSet::new();
    for asked in crate::cases::all().into_iter().flat_map(|(_, asked)| asked) {
        let answer = &asked.answer;
        let value = &answer["value"];
        kinds.insert(answer["answer"].as_str().unwrap().to_owned());
        for kind in ["start", "stopped"] {
            if value[kind].is_object() {
                kinds.insert(kind.to_owned());
            }
        }
        if value["left_out"]
            .as_array()
            .is_some_and(|out| !out.is_empty())
        {
            kinds.insert("left_out".to_owned());
        }
        for word in [
            &value["nothing"]["why"],
            &value["newest"]["state"],
            &value["newest"]["end"]["type"],
        ] {
            kinds.extend(word.as_str().map(str::to_owned));
        }
    }
    let want = [
        "absent",
        "channel-closed",
        "converged",
        "ended",
        "follows-another",
        "lapsed",
        "left_out",
        "no-version",
        "not-declared",
        "ok",
        "out",
        "refused",
        "refused-or-absent",
        "run-goes-on",
        "run-not-begun",
        "runs-its-version",
        "start",
        "stopped",
        "unreadable",
        "waits",
    ];
    assert_eq!(kinds.iter().map(String::as_str).collect::<Vec<_>>(), want);
}
