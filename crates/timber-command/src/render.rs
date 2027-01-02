//! How every command renders the core's answer: the exit code of each of
//! the four answers, the answer as one JSON document, a reason with the
//! source's own words on a line of their own
//! (absent-refused-and-unreadable-are-three-answers), a moment as a
//! person reads a time in UTC, one attestation told by the signer
//! that made it, a change of who signs a channel that waits
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it),
//! each key that an older revision's policy was read without
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused),
//! and how long cache entries are kept
//! (a-length-of-time-is-a-whole-number-and-one-unit).

use std::io::{self, Write};

use serde::Serialize;
use serde_json::Value;
use timber_core::{answer_json, Told, Waits};
use timber_seams::{printable, Keeping, Revision, SeamError, SeamResult, UnknownKey};
use weir_resident::store::DriveId;

/// An answer.
pub const OK: i32 = 0;
/// A refusal.
pub const REFUSED: i32 = 1;
/// Arguments the command cannot read, as the parser exits.
pub const ARGUMENTS: i32 = 2;
/// An unreadable answer.
pub const UNREADABLE: i32 = 3;
/// An absence.
pub const ABSENT: i32 = 4;
/// A CI job's apply whose run has no recorded end, whatever its answer is.
pub const NO_END: i32 = 5;

/// The exit code of `not`.
pub fn code(not: &SeamError) -> i32 {
    match not {
        SeamError::Absent(_) => ABSENT,
        SeamError::Refused(_) => REFUSED,
        SeamError::Unreadable(_) => UNREADABLE,
    }
}

/// The exit code of `answer`.
pub fn exit<T>(answer: &SeamResult<T>) -> i32 {
    answer.as_ref().err().map_or(OK, code)
}

/// The worst of several exit codes: a run with no recorded end over
/// unreadable over refused over absent over an answer.
pub fn worst(codes: impl IntoIterator<Item = i32>) -> i32 {
    let rank = |c: i32| match c {
        NO_END => 4,
        UNREADABLE => 3,
        REFUSED => 2,
        ABSENT => 1,
        _ => 0,
    };
    codes.into_iter().max_by_key(|c| rank(*c)).unwrap_or(OK)
}

/// The most merges that a line of text names.
const MOST_NAMED: usize = 10;

/// `merges`, the newest first, as those that wait for a component's next
/// version: `3 earlier merges wait for the next version: d580a763ce, ...`,
/// `which` before the word where it is not empty; the first ten named, and how
/// many more there are.
pub fn merges_waiting(merges: &[Revision], which: &str) -> String {
    let names: Vec<&str> = merges
        .iter()
        .take(MOST_NAMED)
        .map(|merge| merge.as_str().get(..10).unwrap_or(merge.as_str()))
        .collect();
    let more = match merges.len() - names.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let wait = match merges.len() {
        1 => format!("1 {which}merge waits"),
        n => format!("{n} {which}merges wait"),
    };
    format!("{wait} for the next version: {}{more}", names.join(", "))
}

/// How long cache entries are kept from their push, as the policy file
/// writes a length of time, and whether the givens or the file says so.
pub fn kept(out: &mut dyn Write, keeping: &Keeping) -> io::Result<()> {
    writeln!(
        out,
        "cache entries are kept {} from their push ({})",
        length_of_time(keeping.seconds),
        if keeping.given { "given" } else { "written" }
    )
}

/// `seconds` as a whole number and the largest of `d`, `h`, `m` and `s`
/// that holds it whole, and no time as `0s`; never as weeks, so `30d` and
/// `7d` are shown in one unit.
pub(crate) fn length_of_time(seconds: u64) -> String {
    let (unit, of_unit) = [('d', 86_400), ('h', 3_600), ('m', 60)]
        .into_iter()
        .find(|(_, of_unit)| seconds > 0 && seconds.is_multiple_of(*of_unit))
        .unwrap_or(('s', 1));
    format!("{}{unit}", seconds / of_unit)
}

/// `answer` as one JSON document, in the core's one form.
pub fn json<T: Serialize>(out: &mut dyn Write, answer: &SeamResult<T>) -> io::Result<()> {
    document(out, &answer_json(answer))
}

/// `answer` as one JSON document, as [`json`] writes it, with the drive
/// whose store the command read or recorded in as its member `drive`
/// where its binding was made ([`in_drive`]), and the words of each
/// store's head its writes left out of the ledger as its member
/// `warnings` where there are any ([`with_warnings`]).
pub fn json_warned<T: Serialize>(
    out: &mut dyn Write,
    answer: &SeamResult<T>,
    drive: Option<&DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    let mut value = answer_json(answer);
    in_drive(&mut value, drive);
    with_warnings(&mut value, warnings);
    document(out, &value)
}

/// `warnings`, the words of each store's head an act's writes left out of
/// the trust domain's ledger, set as the member `warnings` of its JSON
/// document `value`; none where there are none
/// (each-store-writes-its-signed-head-into-the-ledger).
pub fn with_warnings(value: &mut Value, warnings: &[String]) {
    if !warnings.is_empty() {
        value["warnings"] = Value::from(warnings.to_vec());
    }
}

/// Each of `warnings` on a line of its own after `warning: `, after an
/// act's answer and before its drive's line.
pub fn warning_lines(out: &mut dyn Write, warnings: &[String]) -> io::Result<()> {
    for warning in warnings {
        writeln!(out, "warning: {warning}")?;
    }
    Ok(())
}

/// The words of each store's head the act of `binding` left out of the
/// ledger; none where no binding was made.
pub fn warnings_of(binding: &SeamResult<crate::Binding>) -> Vec<String> {
    binding
        .as_ref()
        .map(crate::Binding::head_warnings)
        .unwrap_or_default()
}

/// `value`, one JSON document, written as every command writes one.
pub fn document(out: &mut dyn Write, value: &Value) -> io::Result<()> {
    serde_json::to_writer_pretty(&mut *out, value)?;
    writeln!(out)
}

/// The drive whose store a command read or recorded in, `drive`, set as
/// the member `drive` of its JSON document `value`; none where its
/// binding was not made, and so no store was read
/// (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
pub fn in_drive(value: &mut Value, drive: Option<&DriveId>) {
    if let Some(drive) = drive {
        value["drive"] = Value::String(drive.as_str().to_string());
    }
}

/// The line naming the drive whose store a command read or recorded in,
/// last in its text; none where its binding was not made.
pub fn drive_line(out: &mut dyn Write, drive: Option<&DriveId>) -> io::Result<()> {
    match drive {
        Some(drive) => writeln!(out, "drive {}", drive.as_str()),
        None => Ok(()),
    }
}

/// `not` as a person reads it: the `message` of its JSON, timber's own
/// lines after `indent`, [`printable`] since they can name what came from
/// outside, and the source's own words unchanged
/// (absent-refused-and-unreadable-are-three-answers).
pub fn not(out: &mut dyn Write, indent: &str, not: &SeamError) -> io::Result<()> {
    let message = not.message_under(indent);
    out.write_all(message.as_bytes())?;
    if !message.ends_with('\n') {
        writeln!(out)?;
    }
    Ok(())
}

/// `told` on one line: its kind, the check of a verdict or the
/// installation of a report, the digest it is attached to and the
/// provenance it was carried in, the named signer that made it or the
/// signers checked where none did, and whether it counts, with what it names and
/// what it was read for where its names are why it does not
/// (a-claim-counts-only-through-a-signer-the-policy-names).
pub fn told(told: &Told) -> String {
    let kind = told
        .kind
        .map_or_else(|| "a claim in another form".to_string(), |k| k.to_string());
    let of = match (&told.check, &told.installation) {
        (Some(check), _) => format!(" of {check}"),
        (None, Some(installation)) => format!(" of {installation}"),
        (None, None) => String::new(),
    };
    let carried = told
        .carried_in
        .as_ref()
        .map_or_else(String::new, |c| format!(", carried in {c}"));
    let made = match &told.made_by {
        Some(signer) if told.expired => format!("made by {signer}, expired"),
        Some(signer) => format!("made by {signer}"),
        None => {
            let checked: Vec<&str> = told.checked.iter().map(|s| s.as_str()).collect();
            format!("made by no named signer (checked {})", checked.join(", "))
        }
    };
    let counts = if told.counts {
        "counts"
    } else {
        "kept, does not count"
    };
    let why = told
        .is_misnamed()
        .map_or_else(String::new, |misnamed| format!(": {misnamed}"));
    // Whoever made the claim chose the names in it.
    printable(&format!(
        "{kind}{of} on {}{carried}: {made}; {counts}{why}",
        told.on
    ))
}

/// `seconds` since the Unix epoch as an RFC 3339 time in UTC, as every
/// answer names a moment.
pub fn utc(seconds: u64) -> String {
    timber_seams::utc(seconds)
}

/// What a change of a channel's approvers that waits does, and who may
/// sign it: `adds alice; signed by one of casey`.
pub fn changed(waits: &Waits) -> String {
    let mut parts = Vec::new();
    for (verb, listed) in [
        ("adds", &waits.adds),
        ("removes", &waits.removes),
        ("changes", &waits.changes),
    ] {
        if !listed.is_empty() {
            parts.push(format!("{verb} {}", ids(listed)));
        }
    }
    format!(
        "{}; signed by one of {}",
        parts.join(", "),
        ids(&waits.may_sign)
    )
}

/// The change of `channel`'s approvers that waits, on one line under
/// `indent`, as an answer that names one prints it beneath its first
/// line: the head's revision, the policy's digest, what it does and who
/// may sign it.
pub fn waits(
    out: &mut dyn Write,
    indent: &str,
    channel: &dyn std::fmt::Display,
    waits: &Waits,
) -> io::Result<()> {
    writeln!(
        out,
        "{indent}a change of who signs {channel} waits at {}, the policy {}: {}",
        waits.revision,
        waits.over.policy,
        changed(waits)
    )
}

/// Each key that timber does not know and that an older revision's policy
/// was read without, on a line of its own under `indent`: its revision, its
/// table, the key, and the closest key that timber knows where one is close.
pub fn left_out(out: &mut dyn Write, indent: &str, keys: &[UnknownKey]) -> io::Result<()> {
    for UnknownKey {
        revision,
        table,
        key,
        instead,
    } in keys
    {
        let table = table
            .as_ref()
            .map_or_else(String::new, |table| format!("{table} "));
        let closest = instead.as_ref().map_or_else(String::new, |instead| {
            format!(" ({instead} is the closest)")
        });
        writeln!(
            out,
            "{indent}left out of the policy at {revision}: {table}{key}, which timber does not know{closest}"
        )?;
    }
    Ok(())
}

/// Signers by their ids, or no one.
pub fn ids<T: std::fmt::Display>(ids: &[T]) -> String {
    if ids.is_empty() {
        return "no one".into();
    }
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use timber_seams::{ClaimKind, Digest, InstallationName, Seam, SignerId, Source, Why};

    use super::*;

    fn report(made_by: Option<&str>, counts: bool) -> Told {
        Told {
            on: Digest::of(b"index"),
            envelope: Digest::of(b"envelope"),
            kind: Some(ClaimKind::Report),
            check: None,
            installation: Some(InstallationName::new("srv")),
            made_by: made_by.map(SignerId::new),
            expired: false,
            counts,
            checked: vec![SignerId::new("deployer"), SignerId::new("gate")],
            carried_in: None,
            misnamed: None,
        }
    }

    /// A claim whose signer is listed and which names another repository says
    /// so on its line: what it names, and what it was read for.
    #[test]
    fn names_that_count_for_nothing_are_told_on_the_claims_line() {
        let another = Told {
            misnamed: Some(timber_seams::Misnamed::Repository {
                named: timber_seams::Address::parse("https://github.com/acme/site").unwrap(),
                read_for: "https://github.com/acme/shop".into(),
            }),
            ..report(Some("deployer"), false)
        };
        let line = told(&another);
        assert!(
            line.contains("made by deployer; kept, does not count: the report"),
            "{line}"
        );
        for repository in ["acme/site", "acme/shop"] {
            assert!(line.contains(repository), "{line}");
        }
        assert_eq!(line.lines().count(), 1);
    }

    #[test]
    fn length_of_time_keeping_is_shown_in_the_largest_unit_that_holds_it() {
        for (seconds, shown) in [
            (2_592_000, "30d"),
            (129_600, "36h"),
            (5_400, "90m"),
            (1, "1s"),
            (0, "0s"),
            (604_800, "7d"),
        ] {
            assert_eq!(length_of_time(seconds), shown);
        }
    }

    /// The text of an answer that is not one is the `message` of its JSON,
    /// ended with a line's end, and an indent stands before timber's own
    /// lines alone.
    #[test]
    fn error_form_text_is_the_message_of_the_json() {
        let store = Source::new(Seam::Store, "fake");
        for said in [None, Some("denied\nby rule 4"), Some("denied\n")] {
            let mut refused = SeamError::refused(&store, Why::Said, said.map(Into::into));
            if let SeamError::Refused(r) = &mut refused {
                r.unrecorded = Some("disk full".into());
            }
            let text = |indent: &str, answer: &SeamError| {
                let mut out = Vec::new();
                not(&mut out, indent, answer).unwrap();
                String::from_utf8(out).unwrap()
            };
            let json = answer_json::<()>(&Err(refused.clone()));
            let message = json["error"]["message"].as_str().unwrap();
            assert_eq!(text("", &refused), format!("{message}\n"));
            let words = said.map_or(String::new(), |s| format!("{}\n", s.trim_end()));
            assert_eq!(
                text("  ", &refused),
                format!(
                    "  the store (fake) refused: {}\n{words}  \
                     the drive store did not record the refusal: disk full\n",
                    Why::Said
                )
            );
        }
    }

    /// A key of a table with a closest known one, and one at the file's top
    /// level with none: a line each; and no key, no line.
    #[test]
    fn unknown_key_answer_is_a_line_for_each_key_and_none_for_none() {
        let key = |table: Option<&str>, key: &str, instead: Option<&str>| UnknownKey {
            revision: timber_seams::Revision::new("4f2a9c1"),
            table: table.map(str::to_string),
            key: key.into(),
            instead: instead.map(str::to_string),
        };
        let written = |keys: &[UnknownKey]| {
            let mut out = Vec::new();
            left_out(&mut out, "  ", keys).unwrap();
            String::from_utf8(out).unwrap()
        };
        assert_eq!(
            written(&[
                key(Some("[channels.stable]"), "aprovers", Some("approvers")),
                key(None, "colour", None),
            ]),
            "  left out of the policy at 4f2a9c1: [channels.stable] aprovers, which timber does \
             not know (approvers is the closest)\n  \
             left out of the policy at 4f2a9c1: colour, which timber does not know\n"
        );
        assert_eq!(written(&[]), "");
    }

    /// A name from outside in timber's own reason, and in what a claim is told
    /// by, is on that one line; the source's words stay as the source gave them.
    #[test]
    fn a_name_that_breaks_a_line_is_told_on_one() {
        let source = timber_seams::Source::new(timber_seams::Seam::Landing, "fake");
        let words = "first\nsecond";
        let read = SeamError::unreadable(&source, "a\n::error::b", Some(words.into()));
        let mut out = Vec::new();
        not(&mut out, "", &read).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "the landing (fake) could not read a\\n::error::b\nfirst\nsecond\n"
        );
        let line = told(&report(Some("x\r\n::error::y"), true));
        assert!(
            line.ends_with("made by x\\r\\n::error::y; counts"),
            "{line}"
        );
    }

    #[test]
    fn an_address_in_a_reason_is_printed_as_it_is() {
        let source = timber_seams::Source::new(timber_seams::Seam::Store, "registry");
        let read = SeamError::unreadable(&source, "https://[::1]:5000/v2/", None);
        let mut out = Vec::new();
        not(&mut out, "", &read).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "the store (registry) could not read https://[::1]:5000/v2/\n"
        );
    }

    #[test]
    fn a_report_is_one_line_naming_its_installation_and_its_signer() {
        let index = Digest::of(b"index");
        assert_eq!(
            told(&report(Some("deployer"), true)),
            format!("report of srv on {index}: made by deployer; counts")
        );
        assert_eq!(
            told(&report(None, false)),
            format!(
                "report of srv on {index}: made by no named signer (checked deployer, gate); \
                 kept, does not count"
            )
        );
    }
}
