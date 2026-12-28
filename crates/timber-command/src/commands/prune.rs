//! `timber prune [revision]`: each of the repository's cache entries, a
//! build's or a signed result, removed once the keeping time its policy gives
//! at a landed revision has passed since its push, thirty days unless
//! `[cache] keep_days` says otherwise, by default at the local branch's head,
//! as of the host's clock, but each that a branch's newest landing or a
//! landing within the keeping time names, kept however old
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store). A
//! clone that is not whole is refused. It
//! asks the landing, the policy and the store's cache alone, signs
//! nothing and keeps nothing, and removes nothing but cache entries.
//! timber never starts it: what runs it is the operator's, a scheduled
//! workflow of the repository's own, a host's own schedule, or a person
//! (the-core-starts-nothing-after-an-offer-or-a-landing).

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::{prune, Fate, PruneAsk, Pruned};
use timber_seams::{Branch, BuildId, SeamError, SeamResult};

use crate::commands::now;
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct PruneArgs {
    /// The landed revision whose policy gives the keeping time, any name
    /// git reads for a commit; by default the local branch's head.
    pub revision: Option<String>,
    /// The branch that landed it.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// Prune asked over `binding` in the repository at `at`: exit 0 where
/// every entry was answered, the worst of the entries' answers
/// otherwise, and the answer's own code where none was made.
pub fn run(args: &PruneArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    let answer = ask(args, binding, at);
    let _ = if args.json {
        render::json(out, &answer)
    } else {
        text(out, &answer)
    };
    match &answer {
        Err(not) => render::code(not),
        Ok(pruned) => worst(&pruned.entries),
    }
}

fn ask(args: &PruneArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Pruned> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let revision = match &args.revision {
        Some(text) => history.resolve(text)?,
        None => history.head(&branch)?,
    };
    prune(
        &binding.seams,
        &history,
        &PruneAsk {
            branch,
            revision,
            now: now(),
        },
    )
}

/// The worst of the entries' refused and unreadable answers, an entry
/// gone or pushed again since it was listed, and one a landing names or
/// may name, counting as an answer; a lost result and a line that cannot be
/// read count for nothing.
fn worst(entries: &[(BuildId, SeamResult<Fate>)]) -> i32 {
    render::worst(entries.iter().map(|(_, entry)| match entry {
        Ok(_) | Err(SeamError::Absent(_)) => render::OK,
        Err(not) => render::code(not),
    }))
}

/// The branch, the revision and the keeping time, a line of each branch's
/// newest landing, of each lost result and of each line of a landing that
/// cannot be read, then a line per entry:
/// removed with its push moment, gone already, kept until its time
/// passes, kept named by the newest landing of each branch that names
/// it or by a landing within the keeping time, kept since a landing's line
/// may name it, kept since it was pushed again, or why not.
fn text(out: &mut dyn Write, answer: &SeamResult<Pruned>) -> io::Result<()> {
    let pruned = match answer {
        Ok(pruned) => pruned,
        Err(not) => return render::not(out, "", not),
    };
    writeln!(out, "{} at {}", pruned.branch, pruned.revision)?;
    let days = pruned.keeping.days;
    writeln!(
        out,
        "cache entries are kept {days} {} from their push ({})",
        if days == 1 { "day" } else { "days" },
        if pruned.keeping.given {
            "given"
        } else {
            "written"
        }
    )?;
    if pruned.landings.is_empty() {
        writeln!(out, "no branch has a newest landing")?;
    }
    for landing in &pruned.landings {
        writeln!(
            out,
            "newest landing of {} at {}",
            landing.branch, landing.revision
        )?;
    }
    for lost in &pruned.lost {
        writeln!(
            out,
            "{}@{}'s signed result {}, named by the landing {}, is not in the store",
            lost.check, lost.system, lost.result, lost.landing
        )?;
    }
    for unread in &pruned.unread {
        // Escaped, since anyone's commit can hold it.
        let (landing, line) = (&unread.landing, &unread.line.line);
        if unread.line.unknown_form {
            writeln!(
                out,
                "the landing {landing} has the line {line:?}, in a form that this timber does \
                 not know, so no signed result is removed"
            )?
        } else {
            writeln!(
                out,
                "the landing {landing} has the line {line:?}, which cannot be read and names \
                 no signed result"
            )?
        }
    }
    if pruned.entries.is_empty() {
        writeln!(out, "the store holds no cache entry")?;
    }
    for (build, entry) in &pruned.entries {
        match entry {
            Ok(Fate::Removed { pushed: Some(at) }) => {
                writeln!(out, "{build} removed, pushed {}", render::utc(*at))?
            }
            Ok(Fate::Removed { pushed: None }) => {
                writeln!(out, "{build} removed, pushed before push times were kept")?
            }
            Ok(Fate::GoneAlready { .. }) => writeln!(out, "{build} gone already")?,
            Ok(Fate::Kept { pushed, until }) => writeln!(
                out,
                "{build} kept until {}, pushed {}",
                render::utc(*until),
                render::utc(*pushed)
            )?,
            Ok(Fate::MayBeNamed { landing, .. }) => writeln!(
                out,
                "{build} kept, since a line of the landing {landing} may name it"
            )?,
            Ok(Fate::PushedAgain { pushed: Some(at) }) => {
                writeln!(out, "{build} kept, pushed again {}", render::utc(*at))?
            }
            Ok(Fate::PushedAgain { pushed: None }) => {
                writeln!(out, "{build} kept, pushed again with no push time")?
            }
            Ok(Fate::Named {
                landing: Some(landing),
                ..
            }) => writeln!(out, "{build} kept, named by the landing {landing}")?,
            Ok(Fate::Named { branches, .. }) => {
                let names: Vec<&str> = branches.iter().map(Branch::as_str).collect();
                writeln!(
                    out,
                    "{build} kept, named by the newest landing of {}",
                    names.join(", ")
                )?
            }
            Err(not) => render::not(out, &format!("{build}: "), not)?,
        }
    }
    render::left_out(out, "", &pruned.unknown_keys)
}

#[cfg(test)]
mod tests {
    use timber_core::{LineUnread, LostResult};
    use timber_seams::{Check, Digest, Keeping, NewestLanding, Revision, UnreadLine};

    use super::*;

    /// Prune keeps an entry that the newest landing of `bolt/x` names:
    /// the text names `bolt/x` at its newest revision, and the entry kept,
    /// named by `bolt/x`, and the exit is 0.
    #[test]
    fn prune_text_names_each_branchs_newest_landing() {
        let bolt = Branch::new("bolt/x");
        let entries = vec![(
            BuildId::new("site@4f2a9c1"),
            Ok(Fate::Named {
                pushed: Some(1_790_000_000),
                branches: vec![bolt.clone()],
                landing: None,
            }),
        )];
        let pruned = Pruned {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            keeping: Keeping {
                days: 30,
                given: true,
            },
            landings: vec![
                NewestLanding {
                    branch: bolt,
                    revision: Revision::new("b0172a"),
                },
                NewestLanding {
                    branch: Branch::new("main"),
                    revision: Revision::new("4f2a9c1"),
                },
            ],
            unknown_keys: vec![],
            entries,
            lost: vec![],
            unread: vec![],
        };
        let mut out = Vec::new();
        text(&mut out, &Ok(pruned.clone())).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "main at 4f2a9c1\n\
             cache entries are kept 30 days from their push (given)\n\
             newest landing of bolt/x at b0172a\n\
             newest landing of main at 4f2a9c1\n\
             site@4f2a9c1 kept, named by the newest landing of bolt/x\n"
        );
        assert_eq!(worst(&pruned.entries), render::OK);
    }

    #[test]
    fn a_prunes_text_says_a_recent_landing_an_entry_pushed_again_and_a_lost_result() {
        let digest = Digest::of(b"a result");
        let again = |pushed| Ok(Fate::PushedAgain { pushed });
        let pruned = Pruned {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            keeping: Keeping {
                days: 14,
                given: false,
            },
            landings: vec![],
            unknown_keys: vec![],
            entries: vec![
                (
                    BuildId::new("site"),
                    Ok(Fate::Named {
                        pushed: Some(1_790_000_000),
                        branches: vec![],
                        landing: Some(Revision::new("1a2d")),
                    }),
                ),
                (BuildId::new("docs"), again(Some(1_790_000_000))),
                (BuildId::new("old"), again(None)),
            ],
            lost: vec![LostResult {
                check: Check::new("site:make"),
                system: "linux-x64".into(),
                result: digest.clone(),
                landing: Revision::new("1a2d"),
            }],
            unread: vec![],
        };
        let mut out = Vec::new();
        text(&mut out, &Ok(pruned.clone())).unwrap();
        let moment = render::utc(1_790_000_000);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!(
                "main at 4f2a9c1\n\
                 cache entries are kept 14 days from their push (written)\n\
                 no branch has a newest landing\n\
                 site:make@linux-x64's signed result {digest}, named by the landing 1a2d, is \
                 not in the store\n\
                 site kept, named by the landing 1a2d\n\
                 docs kept, pushed again {moment}\n\
                 old kept, pushed again with no push time\n"
            )
        );
        assert_eq!(worst(&pruned.entries), render::OK);
        let json = serde_json::to_value(&pruned).unwrap();
        assert_eq!(
            json["lost"],
            serde_json::json!([{
                "check": "site:make",
                "system": "linux-x64",
                "result": digest,
                "landing": "1a2d",
            }])
        );
        assert_eq!(json["entries"][0]["value"]["landing"], "1a2d", "{json}");
    }

    #[test]
    fn a_prunes_text_says_each_line_that_cannot_be_read_and_the_exit_is_0() {
        let unread = |landing: &str, line: &str, unknown_form| LineUnread {
            landing: Revision::new(landing),
            line: UnreadLine {
                line: line.into(),
                unknown_form,
            },
        };
        let pruned = Pruned {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            keeping: Keeping {
                days: 14,
                given: false,
            },
            landings: vec![],
            unknown_keys: vec![],
            entries: vec![(
                BuildId::new("runs/sha256-a1"),
                Ok(Fate::MayBeNamed {
                    pushed: Some(1_790_000_000),
                    landing: Revision::new("1a2d"),
                }),
            )],
            lost: vec![],
            unread: vec![
                unread("1a2d", "another \u{1b}[2J", true),
                unread("0b1c", "site:make@linux-x64", false),
            ],
        };
        let mut out = Vec::new();
        text(&mut out, &Ok(pruned.clone())).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "main at 4f2a9c1\n\
             cache entries are kept 14 days from their push (written)\n\
             no branch has a newest landing\n\
             the landing 1a2d has the line \"another \\u{1b}[2J\", in a form that this timber \
             does not know, so no signed result is removed\n\
             the landing 0b1c has the line \"site:make@linux-x64\", which cannot be read and \
             names no signed result\n\
             runs/sha256-a1 kept, since a line of the landing 1a2d may name it\n"
        );
        assert_eq!(worst(&pruned.entries), render::OK);
        let json = serde_json::to_value(&pruned).unwrap();
        assert_eq!(
            json["unread"][1],
            serde_json::json!({
                "landing": "0b1c",
                "line": "site:make@linux-x64",
                "unknown_form": false,
            })
        );
        assert_eq!(
            json["entries"][0]["value"]["fate"], "may_be_named",
            "{json}"
        );
    }
}
