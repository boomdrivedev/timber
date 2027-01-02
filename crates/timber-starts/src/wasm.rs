//! The WebAssembly module's one export, for a JavaScript host through
//! wasm-bindgen: the code of [`crate::module`], in JSON text
//! (timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run).

use wasm_bindgen::prelude::*;

/// Judges by timber's rule whether an installation's apply starts, from the
/// JSON text `given`, and answers JSON text. It throws no error: a text that
/// does not read is an answer.
///
/// `given` is `{ "subject", "events", "taken", "now" }`:
///
/// - `subject`: `{ "repository", "branch", "component", "installation",
///   "channel" }`. `branch` is the one whose policy governs the channel, and
///   `channel` is never a pattern.
/// - `events`: timber's store's events in the store's order, each `{ "name",
///   "args" }`, with `"skippable": true` where the caller learned that mark of
///   its schema. The policy is the events `v1.Declared` among them.
/// - `taken`: when the store took each run's begin, by the run's id, in RFC
///   3339. A caller that does not know one leaves it out.
/// - `now`: the caller's time, in RFC 3339.
///
/// The answer is `{ "answer": "ok", "value" }`, or `{ "answer": "unreadable",
/// "error": { "kind", "message" } }`. Of `value`, one of `start`, `nothing` and
/// `stopped` is not null:
///
/// - `start`: `{ "index", "try", "wait_until", "replaces", "asked" }`, the
///   fields of `v1.ApplyStarted` that the rule decides.
/// - `nothing`: `{ "why" }`, with `channel` for `follows-another` and `until`
///   for `waits`.
/// - `stopped`: `{ "event", "name", "words" }`, the first event that this
///   version cannot read, by its place in `events` from 0. The rest of the
///   answer is of the events before it, and the caller writes nothing by it.
///
/// Beside them, `newest` is the newest start that counts and how it stands,
/// `counts` says of each event read whether it is a start, a begin, an end, a
/// lapse or an ask that counts, and `left_out` names each unknown event that
/// was passed over by its mark.
#[wasm_bindgen]
pub fn judge(given: &str) -> String {
    crate::module::judge(given)
}
