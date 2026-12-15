//! How every command renders the core's answer: the exit code of each of
//! the four answers, the answer as one JSON document, a reason with the
//! source's own words on a line of their own
//! (absent-refused-and-unreadable-are-three-answers), a moment as a
//! person reads a time in UTC, and one attestation told by the signer
//! that made it.

use std::io::{self, Write};

use serde::Serialize;
use serde_json::Value;
use timber_core::{answer_json, Told};
use timber_seams::{SeamError, SeamResult};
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

/// The worst of several exit codes: unreadable over refused over absent
/// over an answer.
pub fn worst(codes: impl IntoIterator<Item = i32>) -> i32 {
    let rank = |c: i32| match c {
        UNREADABLE => 3,
        REFUSED => 2,
        ABSENT => 1,
        _ => 0,
    };
    codes.into_iter().max_by_key(|c| rank(*c)).unwrap_or(OK)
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
/// (timber-takes-its-drive-from-drive-timber-drive-or-local).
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

/// `not` as a person reads it: timber's reason, then the source's own
/// words on a line of their own, unchanged
/// (absent-refused-and-unreadable-are-three-answers).
pub fn not(out: &mut dyn Write, indent: &str, not: &SeamError) -> io::Result<()> {
    let mut reason = not.clone();
    let said = match &mut reason {
        SeamError::Absent(_) => None,
        SeamError::Refused(r) => r.said.take(),
        SeamError::Unreadable(u) => u.said.take(),
    };
    writeln!(out, "{indent}{reason}")?;
    if let Some(said) = said {
        out.write_all(said.as_bytes())?;
        if !said.ends_with('\n') {
            writeln!(out)?;
        }
    }
    if let SeamError::Refused(r) = not {
        if let Some(words) = &r.unrecorded {
            writeln!(
                out,
                "{indent}the keeper did not record the refusal: {words}"
            )?;
        }
    }
    Ok(())
}

/// `told` on one line: its kind, the check of a verdict or the
/// installation of a report, the digest it is attached to and the
/// provenance it was carried in, the named signer that made it or the
/// signers checked where none did, and whether it counts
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
    format!("{kind}{of} on {}{carried}: {made}; {counts}", told.on)
}

/// `seconds` since the Unix epoch as an RFC 3339 time in UTC, as every
/// answer names a moment.
pub fn utc(seconds: u64) -> String {
    timber_seams::utc(seconds)
}

#[cfg(test)]
mod tests {
    use timber_seams::{ClaimKind, Digest, InstallationName, SignerId};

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
        }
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
