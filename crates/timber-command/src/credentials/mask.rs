//! The masks that a job asks GitHub for: one for each line of each key that
//! timber read for its apply, so that no program that repeats a key shows it in
//! the job's log (no-tool-repeats-a-secret-or-a-private-name). timber's action
//! never sees these keys and can ask for none of them.
//!
//! GitHub takes a mask from a line of the job's output alone, and shows that
//! line with the value left out. So the line holds the key, and it goes to
//! standard error and nowhere else: never to the answer, a report or the store.
//! The action hands each line of standard error on as it comes, and the answer
//! only once timber ended.

use std::io::{self, Write};

use zeroize::Zeroizing;

/// Asks on `log` for a mask of each line of `value`, without the spaces around it,
/// in one write, so no other line of timber's comes between.
pub fn ask(log: &mut dyn Write, value: &[u8]) -> io::Result<()> {
    let mut asked = Zeroizing::new(Vec::new());
    for line in value.split(|byte| matches!(byte, b'\n' | b'\r')) {
        let line = line.trim_ascii();
        // GitHub answers a mask of nothing with a warning.
        if !line.is_empty() {
            asked.extend_from_slice(b"::add-mask::");
            escape(line, &mut asked);
            asked.push(b'\n');
        }
    }
    log.write_all(&asked)?;
    log.flush()
}

/// `line` written to `to` so that GitHub's runner reads `line` from it. The runner
/// turns `%25`, `%0A` and `%0D` back, so the `%` of each is written `%25`, and no
/// other is.
fn escape(line: &[u8], to: &mut Vec<u8>) {
    for (at, byte) in line.iter().enumerate() {
        to.push(*byte);
        let next = line.get(at + 1..at + 3).unwrap_or_default();
        let escapes = [&b"25"[..], b"0A", b"0D"];
        if *byte == b'%' && escapes.iter().any(|it| it.eq_ignore_ascii_case(next)) {
            to.extend_from_slice(b"25");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(value: &str) -> String {
        let mut log = Vec::new();
        ask(&mut log, value.as_bytes()).unwrap();
        String::from_utf8(log).unwrap()
    }

    /// What GitHub's runner takes from the data of a command.
    fn taken(data: &str) -> String {
        let data = data.replace("%0D", "\r").replace("%0A", "\n");
        data.replace("%25", "%")
    }

    // Requirement: A job asks GitHub to mask each key that timber read

    #[test]
    fn each_line_of_a_key_has_a_mask_of_its_own() {
        assert_eq!(asked("cf-made-up\n"), "::add-mask::cf-made-up\n");
        assert_eq!(
            asked("-----BEGIN-----\r\n  bWFkZQ== \n\n \nup\rlast"),
            "::add-mask::-----BEGIN-----\n::add-mask::bWFkZQ==\n::add-mask::up\n\
             ::add-mask::last\n"
        );
        assert_eq!(asked(" \n"), "");
    }

    /// The runner undoes three escapes, and the mask it then holds is the key.
    /// A `%` that begins none of them stays as it is, since the action repeats
    /// standard error in an error of its own, where the mask finds the key alone.
    #[test]
    fn a_key_that_holds_an_escape_is_masked_as_it_is() {
        for key in ["a%b/c", "a%25b", "%0A", "%%250Dx", "100%", "%2%25"] {
            let said = asked(key);
            let data = said.strip_prefix("::add-mask::").unwrap();
            assert_eq!(taken(data.trim_end_matches('\n')), key, "{said}");
        }
        assert_eq!(asked("a%b/c"), "::add-mask::a%b/c\n");
    }
}
