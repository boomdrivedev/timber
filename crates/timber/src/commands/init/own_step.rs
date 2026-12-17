//! The repository's own step in the workflow timber writes. The job's
//! steps begin with a room between two `# timber:` lines, which timber
//! writes empty and the repository may fill with one step of its own, its
//! action named at a full commit. A file is read against what timber
//! writes in sluice's two ways (sluice's `repository-steps`): by its text,
//! the room's lines taken out and the rest compared line for line; and by
//! its parse as YAML, the room's entries taken out of the job's steps,
//! the two parses equal, so nothing in the room reaches beyond the steps.
//! The form is sluice's and the code timber's own: sluice's reading lives
//! in its binary, which timber does not take
//! (timber-reads-sluice-and-moon-and-neither-knows-timber).

use std::fmt;

use anyhow::{Context, Result};
use yaml_rust2::{Yaml, YamlLoader};

/// The line that opens the room, at the steps' indentation.
pub const OPEN: &str = timber_core::ROOM_OPEN;

/// The line that closes the room.
pub const CLOSE: &str = timber_core::ROOM_CLOSE;

/// The keys of the list the room's step joins: the job's steps.
const STEPS: [&str; 3] = ["jobs", "timber", "steps"];

/// How a file reads against what timber writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// As timber writes it, and whether its room holds a step of the
    /// repository's own.
    AsWritten { own_step: bool },
    /// It differs outside its room.
    Differs(Differs),
    /// Its room is left for a line: one that reaches beyond the steps,
    /// begins a second step, or names an action at other than its commit.
    Left(Left),
}

/// The first line a file differs at from what timber writes, by number,
/// what it holds there and what timber writes there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Differs {
    pub line: usize,
    pub had: Option<String>,
    pub wants: Option<String>,
}

impl fmt::Display for Differs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = |l: &Option<String>| match l {
            Some(l) => format!("{:?}", l.trim()),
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

/// Why a room is left as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftFor {
    /// The line reaches beyond the job's steps.
    LeavesTheSteps,
    /// The line begins a second step of the repository's own.
    SecondStep,
    /// The line names an action at other than its full commit.
    NotPinned,
}

/// The line of the room a file is left for: its number, its text and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub line: usize,
    pub text: String,
    pub why: LeftFor,
}

impl fmt::Display for Left {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let why = match self.why {
            LeftFor::LeavesTheSteps => {
                "which reaches beyond the job's steps: the room holds one step of the job's"
            }
            LeftFor::SecondStep => {
                "which begins a second step of the repository's own, and the room holds one"
            }
            LeftFor::NotPinned => {
                "which names an action at other than its commit: an action in the room is named at a full commit hash, @ and 40 hexadecimal digits, or is a local action, ./…"
            }
        };
        write!(f, "line {}, {:?}, {why}", self.line, self.text.trim())
    }
}

/// A file split into its lines, and the room's lines by their indices,
/// where it has a room: the lines after its opening line and before the
/// first closing line after it.
struct Split<'t> {
    lines: Vec<&'t str>,
    room: Option<(usize, Vec<usize>)>,
}

impl<'t> Split<'t> {
    fn of(text: &'t str) -> Split<'t> {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let trimmed = |i: usize| lines[i].trim();
        let room = (0..lines.len())
            .find(|&i| trimmed(i) == OPEN.trim())
            .and_then(|open| {
                let next = (open + 1..lines.len())
                    .find(|&j| trimmed(j) == OPEN.trim() || trimmed(j) == CLOSE.trim())?;
                (trimmed(next) == CLOSE.trim()).then(|| (open, (open + 1..next).collect()))
            });
        Split { lines, room }
    }

    fn in_room(&self, i: usize) -> bool {
        self.room
            .as_ref()
            .is_some_and(|(_, lines)| lines.contains(&i))
    }

    /// Its lines outside the room, each with its number.
    fn kept(&self) -> Vec<(usize, &'t str)> {
        (0..self.lines.len())
            .filter(|&i| !self.in_room(i))
            .map(|i| (i + 1, self.lines[i]))
            .collect()
    }

    /// The file with the room's first `n` lines alone.
    fn with(&self, n: usize) -> String {
        let room: &[usize] = self.room.as_ref().map_or(&[], |(_, l)| l);
        (0..self.lines.len())
            .filter(|i| !room.contains(i) || room.iter().position(|r| r == i) < Some(n))
            .map(|i| self.lines[i])
            .collect()
    }

    fn room_lines(&self) -> &[usize] {
        self.room.as_ref().map_or(&[], |(_, l)| l)
    }

    fn plain(&self, i: usize) -> String {
        self.lines[i].trim_end_matches(['\n', '\r']).to_string()
    }
}

/// The first line `had`'s lines differ at from `wants`'.
fn first_difference(
    had: &[(usize, &str)],
    wants: &[(usize, &str)],
    ends: usize,
) -> Option<Differs> {
    let n = (0..had.len().max(wants.len()))
        .find(|&i| had.get(i).map(|(_, l)| *l) != wants.get(i).map(|(_, l)| *l))?;
    let plain = |l: &str| l.trim_end_matches(['\n', '\r']).to_string();
    Some(Differs {
        line: had.get(n).map_or(ends + 1, |(at, _)| *at),
        had: had.get(n).map(|(_, l)| plain(l)),
        wants: wants.get(n).map(|(_, l)| plain(l)),
    })
}

/// `text` parsed as one YAML document.
fn parsed(text: &str) -> Option<Yaml> {
    let mut docs = YamlLoader::load_from_str(text).ok()?;
    (docs.len() == 1).then(|| docs.remove(0))
}

/// The job's steps in `doc`.
fn steps(doc: &mut Yaml) -> Option<&mut Vec<Yaml>> {
    let mut at = doc;
    for key in STEPS {
        at = match at {
            Yaml::Hash(h) => h.get_mut(&Yaml::String(key.into()))?,
            _ => return None,
        };
    }
    match at {
        Yaml::Array(steps) => Some(steps),
        _ => None,
    }
}

/// The entries `text` adds to `wants`' steps in one run, the rest of its
/// parse being `wants`'; none where it reads otherwise.
fn added(text: &str, wants: &Yaml) -> Option<Vec<Yaml>> {
    let mut doc = parsed(text)?;
    let mut wanted = wants.clone();
    let s = steps(&mut wanted)?.clone();
    let f = steps(&mut doc)?;
    let k = f.len().checked_sub(s.len())?;
    let p = (0..=s.len()).find(|&p| f[..p] == s[..p] && f[p + k..] == s[p..])?;
    let run: Vec<Yaml> = f.drain(p..p + k).collect();
    (doc == wanted).then_some(run)
}

/// Whether `uses` names a local action, `./…`, or an action at a full
/// commit hash, `@` and 40 hexadecimal digits.
fn pinned(uses: &str) -> bool {
    uses.starts_with("./")
        || uses.rsplit_once('@').is_some_and(|(_, commit)| {
            commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit())
        })
}

/// `had` read against `wants`, what timber writes: differing outside its
/// room, naming the first line it differs at; left for a line of its room
/// that reaches beyond the job's steps, begins a second step, or names an
/// action at other than its commit; or as timber writes it, with or
/// without the repository's own step. Unreadable only where `wants` is no
/// workflow with steps, which timber never writes.
pub fn read(had: &str, wants: &str) -> Result<Reading> {
    let h = Split::of(had);
    let w = Split::of(wants);
    if let Some(d) = first_difference(&h.kept(), &w.kept(), h.lines.len()) {
        return Ok(Reading::Differs(d));
    }
    let mut wanted = parsed(wants).context("what timber writes is no YAML document")?;
    steps(&mut wanted).context("what timber writes holds no job's steps")?;
    let room = h.room_lines();
    let left = |n: usize, why: LeftFor| {
        let at = room[n];
        Ok(Reading::Left(Left {
            line: at + 1,
            text: h.plain(at),
            why,
        }))
    };
    // The line that reaches beyond the steps is the one after the most of
    // the room's lines the parse still reads as timber writes them.
    let Some(run) = added(&h.with(room.len()), &wanted) else {
        let n = (0..room.len())
            .rev()
            .find(|&n| added(&h.with(n), &wanted).is_some())
            .unwrap_or(0);
        return left(n, LeftFor::LeavesTheSteps);
    };
    // A second step begins at the line that first makes the room's
    // entries two.
    if run.len() > 1 {
        let n = (1..=room.len())
            .find(|&n| added(&h.with(n), &wanted).is_some_and(|run| run.len() > 1))
            .unwrap_or(room.len());
        return left(n - 1, LeftFor::SecondStep);
    }
    let unpinned = run.first().and_then(|step| match &step["uses"] {
        Yaml::BadValue => None,
        Yaml::String(uses) if pinned(uses) => None,
        _ => Some(()),
    });
    if unpinned.is_some() {
        let n = (0..room.len())
            .find(|&n| {
                let line = h.lines[room[n]].trim_start();
                line.trim_start_matches("- ")
                    .trim_start()
                    .starts_with("uses:")
            })
            .unwrap_or(0);
        return left(n, LeftFor::NotPinned);
    }
    Ok(Reading::AsWritten {
        own_step: !run.is_empty(),
    })
}

/// `wants`, what timber writes, with `had`'s room carried into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Carry {
    /// The file written so, and whether its room holds a step of the
    /// repository's own.
    Carried { text: String, own_step: bool },
    /// The room is left for a line, by its line in `had`.
    Left(Left),
}

/// `wants` with the lines of `had`'s room carried between its two lines,
/// read against `wants` so a room left for a line is named by its line in
/// `had`; nothing carried where `had` holds no room.
pub fn carry(had: &str, wants: &str) -> Result<Carry> {
    let h = Split::of(had);
    let w = Split::of(wants);
    let open = w
        .room
        .as_ref()
        .map(|(open, _)| *open)
        .context("what timber writes holds no room")?;
    let room = h.room_lines();
    let mut text = String::new();
    for (i, line) in w.lines.iter().enumerate() {
        text.push_str(line);
        if i == open {
            for &at in room {
                text.push_str(h.lines[at]);
                if !h.lines[at].ends_with('\n') {
                    text.push('\n');
                }
            }
        }
    }
    match read(&text, wants)? {
        Reading::AsWritten { own_step } => Ok(Carry::Carried { text, own_step }),
        Reading::Left(l) => {
            let at = room[l.line - open - 2];
            Ok(Carry::Left(Left {
                line: at + 1,
                text: h.plain(at),
                ..l
            }))
        }
        Reading::Differs(d) => {
            anyhow::bail!("the room's lines carried into what timber writes differ from it: {d}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A commit of 40 hexadecimal digits.
    const COMMIT: &str = "8d0f2d5c1b7e4a6f9c3b2a1d0e9f8a7b6c5d4e3f";

    /// What timber writes for one installation's credential, as the core
    /// writes it.
    const WRITTEN: &str = "\
# Written by `timber init actions` from the policy at main's landed head:
name: timber
on:
  push:
    branches: [main, 'bolt/**']
  delete:
  workflow_dispatch:
    inputs:
      drive: {required: true}
      channel: {}
permissions: {}
jobs:
  timber:
    runs-on: ${{ inputs.machine || 'ubuntu-latest' }}
    permissions:
      contents: write
    steps:
      # timber: your own step, before timber's action
      # timber: end of your own step
      - uses: boomdrivedev/timber-action@v1
        with:
          registry: ${{ vars.TIMBER_REGISTRY }}
          credentials: |
            ${{ (inputs.channel == 'beta') && format('gh-release={0}', env.TIMBER_GH_RELEASE || secrets.TIMBER_GH_RELEASE) || '' }}
";

    /// The line of [`WRITTEN`] its room opens at, numbered from 1.
    const OPENS_AT: usize = 18;

    /// [`WRITTEN`] with `lines` in its room.
    fn with_room(lines: &str) -> String {
        WRITTEN.replacen(
            &format!("{OPEN}\n"),
            &format!("{OPEN}\n{}", lines.trim_start_matches('\n')),
            1,
        )
    }

    /// One step of 1Password's, at `at`.
    fn one_password(at: &str) -> String {
        format!(
            "      - uses: 1password/load-secrets-action@{at} # v2\n\
             \x20       with:\n\
             \x20         export-env: true\n\
             \x20       env:\n\
             \x20         OP_SERVICE_ACCOUNT_TOKEN: ${{{{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}}}\n\
             \x20         TIMBER_GH_RELEASE: op://ci/gh-release/token\n"
        )
    }

    #[test]
    fn own_step_as_written_empty() {
        assert_eq!(
            read(WRITTEN, WRITTEN).unwrap(),
            Reading::AsWritten { own_step: false }
        );
        assert_eq!(
            WRITTEN.lines().nth(OPENS_AT - 1),
            Some(OPEN),
            "the room opens elsewhere"
        );
    }

    #[test]
    fn own_step_as_written_with_one_step() {
        let had = with_room(&one_password(COMMIT));
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::AsWritten { own_step: true }
        );
    }

    #[test]
    fn own_step_differs_at_its_first_line() {
        let had = WRITTEN.replace("branches: [main, 'bolt/**']", "branches: [main]");
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::Differs(Differs {
                line: 5,
                had: Some("    branches: [main]".into()),
                wants: Some("    branches: [main, 'bolt/**']".into()),
            })
        );
        let unclosed = WRITTEN.replacen(&format!("{CLOSE}\n"), "", 1);
        match read(&unclosed, WRITTEN).unwrap() {
            Reading::Differs(d) => {
                assert_eq!(d.line, OPENS_AT + 1, "{d}");
                assert_eq!(d.wants.as_deref(), Some(CLOSE));
            }
            other => panic!("{other:?}"),
        }
        let by_hand = "name: release\non: push\n";
        match read(by_hand, WRITTEN).unwrap() {
            Reading::Differs(d) => {
                assert_eq!(d.line, 1, "{d}");
                assert_eq!(
                    d.to_string(),
                    "line 1 holds \"name: release\", where timber writes \"# Written by `timber init actions` from the policy at main's landed head:\""
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn own_step_two_steps_in_the_room() {
        let had = with_room(&format!(
            "{}      - run: echo second\n",
            one_password(COMMIT)
        ));
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::Left(Left {
                line: OPENS_AT + 7,
                text: "      - run: echo second".into(),
                why: LeftFor::SecondStep,
            })
        );
    }

    #[test]
    fn own_step_a_line_that_leaves_the_steps() {
        let had = with_room("      - uses: ./local\n    environment: production\n"); // boom: allow environment
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::Left(Left {
                line: OPENS_AT + 2,
                text: "    environment: production".into(), // boom: allow environment
                why: LeftFor::LeavesTheSteps,
            })
        );
    }

    #[test]
    fn own_step_a_string_that_swallows_timbers_lines() {
        let had = with_room("      - run: echo fine\n      - run: 'open\n");
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::Left(Left {
                line: OPENS_AT + 2,
                text: "      - run: 'open".into(),
                why: LeftFor::LeavesTheSteps,
            })
        );
        let held = with_room("      - run: 'a long\n          line'\n");
        assert_eq!(
            read(&held, WRITTEN).unwrap(),
            Reading::AsWritten { own_step: true }
        );
    }

    #[test]
    fn own_step_an_action_at_a_tag() {
        let had = with_room(&one_password("v2"));
        let reading = read(&had, WRITTEN).unwrap();
        assert_eq!(
            reading,
            Reading::Left(Left {
                line: OPENS_AT + 1,
                text: "      - uses: 1password/load-secrets-action@v2 # v2".into(),
                why: LeftFor::NotPinned,
            })
        );
        let Reading::Left(left) = reading else {
            unreachable!()
        };
        assert!(left.to_string().contains("full commit hash"), "{left}");
    }

    #[test]
    fn own_step_an_action_at_its_commit() {
        let had = with_room(&one_password(COMMIT));
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::AsWritten { own_step: true }
        );
        let short = with_room(&one_password(&COMMIT[..39]));
        assert!(matches!(
            read(&short, WRITTEN).unwrap(),
            Reading::Left(Left {
                why: LeftFor::NotPinned,
                ..
            })
        ));
    }

    #[test]
    fn own_step_a_local_action() {
        let had = with_room("      - uses: ./.github/actions/secrets\n");
        assert_eq!(
            read(&had, WRITTEN).unwrap(),
            Reading::AsWritten { own_step: true }
        );
        let run = with_room("      - run: echo \"TIMBER_GH_RELEASE=x\" >> \"$GITHUB_ENV\"\n");
        assert_eq!(
            read(&run, WRITTEN).unwrap(),
            Reading::AsWritten { own_step: true }
        );
    }

    #[test]
    fn own_step_carried_into_a_new_file() {
        let step = one_password(COMMIT);
        let older = with_room(&step).replace("branches: [main, 'bolt/**']", "branches: [main]");
        assert!(matches!(
            read(&older, WRITTEN).unwrap(),
            Reading::Differs(_)
        ));
        match carry(&older, WRITTEN).unwrap() {
            Carry::Carried { text, own_step } => {
                assert!(own_step);
                assert_eq!(text, with_room(&step));
                assert_eq!(
                    read(&text, WRITTEN).unwrap(),
                    Reading::AsWritten { own_step: true }
                );
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(
            carry(WRITTEN, WRITTEN).unwrap(),
            Carry::Carried {
                text: WRITTEN.into(),
                own_step: false
            }
        );
        assert_eq!(
            carry("name: release\non: push\n", WRITTEN).unwrap(),
            Carry::Carried {
                text: WRITTEN.into(),
                own_step: false
            }
        );
        let tagged = with_room(&one_password("v2"))
            .replace("branches: [main, 'bolt/**']", "branches: [main]");
        assert_eq!(
            carry(&tagged, WRITTEN).unwrap(),
            Carry::Left(Left {
                line: OPENS_AT + 1,
                text: "      - uses: 1password/load-secrets-action@v2 # v2".into(),
                why: LeftFor::NotPinned,
            })
        );
    }
}
