//! `timber qualify <version> --for <channel>`: a version compared with the
//! checks that the channel requires of it, and the landing asked for each
//! one missing; `--due` takes the newest version that the channel can take,
//! the one whose checks `timber status` shows
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! It prints how each check stands and what the landing said of a run, and
//! waits for none. A check that failed is an answer, so the exit is 0 with
//! one as with none, and an ask that the landing refuses exits as each
//! refusal does (absent-refused-and-unreadable-are-three-answers).

use std::io::{self, Write};
use std::path::Path;

use clap::{ArgGroup, Args};
use timber_core::{qualify, LandingSays, Qualified, QualifiedCheck, QualifyAsk, Which};
use timber_seams::{
    printable, Branch, ChannelName, ComponentName, SeamError, SeamResult, Standing, Version,
};

use crate::{render, Binding};

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("which").required(true).args(["version", "due"])))]
pub struct QualifyArgs {
    /// The version to compare, bare of its component's prefix.
    pub version: Option<String>,
    /// Take the newest version that the channel can take: the newest that
    /// the channel it promotes from ever moved to, or, where it promotes
    /// from none, the newest published. It asks for nothing where a check of
    /// that version failed.
    #[arg(long)]
    pub due: bool,
    /// The channel whose checks the version needs.
    #[arg(long = "for", value_name = "CHANNEL")]
    pub channel: String,
    /// The component the version is of; needed only where more than one
    /// is declared.
    #[arg(long)]
    pub component: Option<String>,
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive whose store this command reads; by default the drive
    /// `TIMBER_DRIVE` names, else the one that keeps this repository, else
    /// this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

pub fn run(
    args: &QualifyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let answer = ask(args, binding, at);
    let _ = if args.json {
        render::json_warned(out, &answer, drive, &[])
    } else {
        text(out, &answer).and_then(|()| render::drive_line(out, drive))
    };
    render::exit(&answer)
}

fn ask(args: &QualifyArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Qualified> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let ask = QualifyAsk {
        branch: Branch::new(&args.branch),
        component: args.component.as_ref().map(ComponentName::new),
        channel: ChannelName::new(&args.channel),
        which: match &args.version {
            Some(version) => Which::Version(Version::new(version)),
            None => Which::Due,
        },
    };
    qualify(&binding.seams, &history, &ask)
}

/// The version, its revision and how many checks the channel requires of
/// it, then a line for each check, its name padded to the longest.
fn text(out: &mut dyn Write, answer: &SeamResult<Qualified>) -> io::Result<()> {
    let qualified = match answer {
        Ok(qualified) => qualified,
        Err(not) => return render::not(out, "", not),
    };
    let Qualified {
        component,
        channel,
        version,
        revision,
        checks,
        unknown_keys,
    } = qualified;
    write!(out, "{component} {version} at {revision}")?;
    match checks.len() {
        0 => writeln!(out, ": {channel} requires no check of a version")?,
        1 => writeln!(out, " needs 1 check for {channel}")?,
        several => writeln!(out, " needs {several} checks for {channel}")?,
    }
    let names = checks.iter().map(|c| c.standing.check.as_str());
    let width = names.map(|name| name.chars().count()).max().unwrap_or(0);
    for check in checks {
        let name = check.standing.check.as_str();
        writeln!(
            out,
            "  {name:<width$}  {}",
            printable(&stands(check, version))
        )?;
    }
    render::left_out(out, "  ", unknown_keys)
}

/// How `check` stands for `version` in words, and what the landing said of
/// it where it was asked for.
fn stands(check: &QualifiedCheck, version: &Version) -> String {
    let standing = match &check.standing.standing {
        Standing::Passed { by, .. } => format!("passed by {by}"),
        Standing::Failed { by } => format!("failed by {by}; {version} cannot meet it"),
        Standing::Missing { expired: None } => "missing".to_string(),
        Standing::Missing { expired: Some(by) } => {
            format!("missing; {by} passed it, and its identity has expired")
        }
    };
    match &check.asked {
        None => standing,
        Some(says) => format!("{standing}; {}", said(says)),
    }
}

/// `asked of sluice, waiting: <its words>`: the landing asked, the state it
/// answered, and why where it said.
fn said(says: &LandingSays) -> String {
    let LandingSays { by, state } = says;
    let asked = format!("asked of {}, {}", by.profile, state.name());
    match state.why() {
        Some(why) => format!("{asked}: {why}"),
        None => asked,
    }
}
