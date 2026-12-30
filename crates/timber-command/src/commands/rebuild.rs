//! `timber rebuild [revision]`: the drive's record of the versions
//! published and of the installations' reports, rebuilt into the drive store
//! from what the store and git hold, for the components the policy file
//! declares at a landed revision; by default the local branch's head
//! (every-record-is-readable-with-no-timber-process-running). It records
//! nothing but publishes and reports, appends no promotion, and never
//! rewrites what the drive store holds.

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::{rebuild, RebuildAsk, Rebuilt, RecordedAs};
use timber_seams::{printable, Branch, SeamError, SeamResult};

use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct RebuildArgs {
    /// The landed revision whose policy file declares the components, any
    /// name git reads for a commit; by default the local branch's head.
    pub revision: Option<String>,
    /// The branch that landed it.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else the one that keeps
    /// this repository, else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

pub fn run(
    args: &RebuildArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let answer = ask(args, binding, at);
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let warnings = render::warnings_of(binding);
    let _ = if args.json {
        render::json_warned(out, &answer, drive, &warnings)
    } else {
        text(out, &answer)
            .and_then(|()| render::warning_lines(out, &warnings))
            .and_then(|()| render::drive_line(out, drive))
    };
    match &answer {
        Ok(rebuilt) => render::worst(
            rebuilt
                .entries
                .iter()
                .map(|(_, a)| render::exit(a))
                .chain(rebuilt.reports.iter().map(|(_, a)| render::exit(a))),
        ),
        Err(not) => render::code(not),
    }
}

fn ask(args: &RebuildArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Rebuilt> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let revision = match &args.revision {
        Some(text) => history.resolve(text)?,
        None => history.head(&branch)?,
    };
    let ask = RebuildAsk {
        branch,
        revision,
        store: binding.store.clone(),
    };
    rebuild(&binding.seams, &history, &ask)
}

fn text(out: &mut dyn Write, answer: &SeamResult<Rebuilt>) -> io::Result<()> {
    let rebuilt = match answer {
        Ok(rebuilt) => rebuilt,
        Err(not) => return render::not(out, "", not),
    };
    if rebuilt.entries.is_empty() {
        writeln!(out, "the store and git hold no version to record")?;
    }
    for (entry, written) in &rebuilt.entries {
        let line = printable(&format!(
            "{} {} ({}) from {}",
            entry.component, entry.version, entry.tag, entry.revision
        ));
        match written {
            Ok(RecordedAs::Recorded) => writeln!(out, "{line}: recorded")?,
            Ok(RecordedAs::Held) => writeln!(out, "{line}: held")?,
            Err(not) => {
                writeln!(out, "{line}:")?;
                render::not(out, "  ", not)?;
            }
        }
    }
    for (report, written) in &rebuilt.reports {
        let line = printable(&format!(
            "report of {} of {} on {}",
            report.installation, report.component, report.index
        ));
        match written {
            Ok(RecordedAs::Recorded) => writeln!(out, "{line}: recorded")?,
            Ok(RecordedAs::Held) => writeln!(out, "{line}: held")?,
            Err(not) => {
                writeln!(out, "{line}:")?;
                render::not(out, "  ", not)?;
            }
        }
    }
    render::left_out(out, "", &rebuilt.unknown_keys)
}
