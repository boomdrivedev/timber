//! Each input timber reads has one table of wrong cases
//! (wrong-input-is-one-table-of-cases-for-each-input): one test beside the
//! input's reader that reads every file of the `wrong/` folder beside it
//! with insta's `glob!`, each file a whole input, and compares what the
//! reader answers for it with the case's snapshot under `snapshots/`. The
//! table holds one case for each kind of refusal, a kind being the words
//! a refusal says: a second key or value refused in the same words is no
//! case of its own.
//!
//! This module renders what one case answers, as its snapshot holds it:
//! each question asked of the input with its answer, in the words the
//! command line prints for a person, and `answered` where it answers.
//! The questions that answer alike share one line, in the order they were
//! first asked, so a refusal that every question meets is read once.
//!
//! A case marks a value that stands for a credential by writing
//! [`SECRET`] in it, and no answer repeats it (timber-keeps-no-credential).

use std::fmt::Display;
use std::path::Path;

/// What a case writes in a value that stands for a credential.
pub(crate) const SECRET: &str = "SECRET";

/// Each of `asked`, a question and its answer, rendered, the questions
/// answering alike on one line; none repeating a value marked
/// [`SECRET`].
pub(crate) fn answers<T, E: Display>(
    asked: impl IntoIterator<Item = (String, Result<T, E>)>,
) -> String {
    let mut lines: Vec<(Vec<String>, String)> = Vec::new();
    for (question, answer) in asked {
        let answer = match answer {
            Ok(_) => "answered".to_string(),
            Err(not) => not.to_string(),
        };
        assert!(
            !answer.contains(SECRET),
            "{question} repeated a credential: {answer}"
        );
        match lines.iter_mut().find(|(_, said)| *said == answer) {
            Some((questions, _)) => questions.push(question),
            None => lines.push((vec![question], answer)),
        }
    }
    lines
        .into_iter()
        .map(|(questions, answer)| format!("{}: {answer}\n", questions.join(", ")))
        .collect()
}

/// The target's table the case file `case` holds, as an installation's
/// `target.<profile>` table in the policy file writes it and the policy
/// carries it to its target.
pub(crate) fn settings(case: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(case).unwrap();
    let table: toml::Table = toml::from_str(&text).unwrap();
    serde_json::to_value(table).unwrap()
}
