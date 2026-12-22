//! A workflow already in the checkout, read against what timber writes by
//! its bytes: equal, it is as timber writes it; else it differs at its
//! first line that differs, numbered from 1, naming what the file holds
//! there and what timber writes there, nothing past either's end. The job
//! runs no step but timber's action
//! (a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action), so the
//! file keeps no room for the repository's own lines, and a step of its
//! own differs at its first line.

use std::fmt;

/// How a file reads against what timber writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// Its bytes are those timber writes.
    AsWritten,
    /// It differs at a line.
    Differs(Differs),
}

/// The first line a file differs at from what timber writes, by number
/// from 1, what it holds there and what timber writes there, each without
/// its line's end; `None` past either's end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Differs {
    pub line: usize,
    pub had: Option<String>,
    pub wants: Option<String>,
}

impl fmt::Display for Differs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = |l: &Option<String>| match l {
            Some(l) => format!("{l:?}"),
            None => "nothing".into(),
        };
        write!(
            f,
            "line {} holds {}, where timber writes {}",
            self.line,
            shown(&self.had),
            shown(&self.wants)
        )
    }
}

/// `had`, a file's bytes, read against `wants`, timber's.
pub fn read(had: &[u8], wants: &[u8]) -> Reading {
    if had == wants {
        return Reading::AsWritten;
    }
    let lines = |bytes: &[u8]| -> Vec<Vec<u8>> {
        bytes
            .split_inclusive(|b| *b == b'\n')
            .map(<[u8]>::to_vec)
            .collect()
    };
    let (had, wants) = (lines(had), lines(wants));
    let at = (0..had.len().max(wants.len()))
        .find(|&i| had.get(i) != wants.get(i))
        .unwrap_or(had.len().min(wants.len()));
    let plain =
        |l: &Vec<u8>| String::from_utf8_lossy(l.strip_suffix(b"\n").unwrap_or(l)).into_owned();
    Reading::Differs(Differs {
        line: at + 1,
        had: had.get(at).map(plain),
        wants: wants.get(at).map(plain),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The end of what timber writes: its job's one step.
    const WRITTEN: &str = "\
name: timber
on:
  push:
    branches: [main, 'bolt/**']
jobs:
  timber:
    steps:
      - uses: boomdrivedev/timber-action@v1
        with:
          drive: ${{ vars.TIMBER_DRIVE }}
          credentials: ${{ secrets.TIMBER_CREDENTIALS }}
";

    fn read_text(had: &str) -> Reading {
        read(had.as_bytes(), WRITTEN.as_bytes())
    }

    /// The line at which `reading` differs, it differing.
    fn differs(reading: Reading) -> Differs {
        match reading {
            Reading::Differs(differs) => differs,
            Reading::AsWritten => panic!("read as timber writes it"),
        }
    }

    #[test]
    fn reading_as_written() {
        assert_eq!(read_text(WRITTEN), Reading::AsWritten);
    }

    #[test]
    fn reading_differs_at_its_first_line() {
        let had = WRITTEN
            .replace("branches: [main, 'bolt/**']", "branches: [main]")
            .replace("drive: ${{ vars.TIMBER_DRIVE }}", "drive: deneb");
        let at = differs(read_text(&had));
        assert_eq!(
            at,
            Differs {
                line: 4,
                had: Some("    branches: [main]".into()),
                wants: Some("    branches: [main, 'bolt/**']".into()),
            }
        );
        assert_eq!(
            at.to_string(),
            "line 4 holds \"    branches: [main]\", where timber writes \"    branches: [main, 'bolt/**']\""
        );
    }

    #[test]
    fn reading_a_file_longer_than_timbers() {
        let had = format!("{WRITTEN}      - run: echo after\n");
        assert_eq!(
            differs(read_text(&had)),
            Differs {
                line: 12,
                had: Some("      - run: echo after".into()),
                wants: None,
            }
        );
    }

    #[test]
    fn reading_a_file_shorter_than_timbers() {
        let last = "          credentials: ${{ secrets.TIMBER_CREDENTIALS }}";
        let had = WRITTEN.replace(&format!("{last}\n"), "");
        let at = differs(read_text(&had));
        assert_eq!(
            at,
            Differs {
                line: 11,
                had: None,
                wants: Some(last.into()),
            }
        );
        assert!(
            at.to_string().starts_with("line 11 holds nothing, where"),
            "{at}"
        );
    }

    /// A step of the repository's own before timber's action, such as one
    /// that loads a credential from a vault, differs at its first line.
    #[test]
    fn reading_a_step_of_its_own() {
        let own = "      - uses: 1password/load-secrets-action@8d0f2d5c1b7e4a6f9c3b2a1d0e9f8a7b6c5d4e3f # v2\n        with:\n          export-env: true\n";
        let had = WRITTEN.replacen("    steps:\n", &format!("    steps:\n{own}"), 1);
        assert_eq!(
            differs(read_text(&had)),
            Differs {
                line: 8,
                had: own.lines().next().map(String::from),
                wants: Some("      - uses: boomdrivedev/timber-action@v1".into()),
            }
        );
    }
}
