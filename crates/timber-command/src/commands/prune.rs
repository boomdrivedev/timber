//! `timber prune [revision]`: each of the repository's cache entries
//! removed once the keeping time its policy gives at a landed revision
//! has passed since its push, thirty days unless `[cache] keep_days`
//! says otherwise, by default at the local branch's head, as of the
//! host's clock, but each that a passing verdict of a branch's newest
//! landing names, kept however old
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store). It
//! asks the landing, the policy and the store's cache alone, signs
//! nothing and keeps nothing, and removes nothing but cache entries.
//! timber never starts it: what runs it is the operator's, a scheduled
//! workflow of the repository's own, a host's own schedule, or a person
//! (the-core-starts-nothing-after-an-offer-or-a-landing).

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::{prune, Fate, PruneAsk, Pruned};
use timber_seams::{Branch, BuildId, Read, SeamError, SeamResult};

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
/// gone since it was listed, and one a newest landing names, counting as
/// an answer.
fn worst(entries: &[(BuildId, SeamResult<Fate>)]) -> i32 {
    render::worst(entries.iter().map(|(_, entry)| match entry {
        Ok(_) | Err(SeamError::Absent(_)) => render::OK,
        Err(not) => render::code(not),
    }))
}

/// The branch, the revision and the keeping time, a line of each branch's
/// newest landing, saying when the landings were fetched and the remote's
/// words where they were read as last fetched, then a line per entry:
/// removed with its push moment, gone already, kept until its time
/// passes, kept named by the newest landing of each branch that names
/// it, or why not.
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
    if let Read::Kept { at, said } = &pruned.read {
        writeln!(out, "newest landings as last fetched {}", render::utc(*at))?;
        for line in said.lines() {
            writeln!(out, "  {line}")?;
        }
    }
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
    use timber_seams::{Keeping, NewestLanding, Revision};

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
            read: Read::Source,
            unknown_keys: vec![],
            entries,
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
}
