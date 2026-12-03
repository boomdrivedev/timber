//! What one case of an input's table of wrong cases answers, as its
//! snapshot holds it (wrong-input-is-one-table-of-cases-for-each-input):
//! each question asked of the input with its answer, in the words the
//! command line prints for a person, and `answered` where it answers.
//! The questions that answer alike share one line, in the order they were
//! first asked, so a refusal that every question meets is read once.

use std::fmt::Display;

/// Each of `asked`, a question and its answer, rendered, the questions
/// answering alike on one line.
pub(crate) fn answers<T, E: Display>(
    asked: impl IntoIterator<Item = (String, Result<T, E>)>,
) -> String {
    let mut lines: Vec<(Vec<String>, String)> = Vec::new();
    for (question, answer) in asked {
        let answer = match answer {
            Ok(_) => "answered".to_string(),
            Err(not) => not.to_string(),
        };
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
