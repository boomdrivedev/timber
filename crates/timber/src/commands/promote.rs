//! `timber promote <version> --to <channel>`: a person's move of a channel
//! to a version of its component asked, checked as every check checks it
//! but for its signature, and answered for a member to sign on their own
//! device, nothing signed or appended
//! (a-yes-that-moves-a-channel-is-the-members-signed-ask); `--back` asks
//! the move to the version its head moved from (offering-is-never-trusting,
//! a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-channel-is-its-component-and-its-name,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head). It
//! reads the asker's time from the clock and hands it to the core, which
//! reads none.

use std::io::{self, Write};
use std::path::Path;

use clap::{ArgGroup, Args};
use timber_core::{promote, Asked, Followed, Mirrored, PromoteAsk, Promoted, To};
use timber_seams::{Branch, ChannelName, ComponentName, Moved, SeamError, SeamResult, Version};

use crate::commands::now;
use crate::{render, Binding};

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("where").required(true).args(["version", "back"])))]
pub struct PromoteArgs {
    /// The version to promote, bare of its component's prefix.
    #[arg(conflicts_with = "back")]
    pub version: Option<String>,
    /// The channel to move.
    #[arg(long)]
    pub to: String,
    /// Move the channel back to the version its head moved from.
    #[arg(long)]
    pub back: bool,
    /// The version the channel is expected at; refused where it is
    /// elsewhere.
    #[arg(long)]
    pub from: Option<String>,
    /// The component the version is of; needed only where more than one
    /// is declared.
    #[arg(long)]
    pub component: Option<String>,
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else `local`.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

pub fn run(
    args: &PromoteArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let answer = ask(args, binding, at);
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let _ = if args.json {
        render::json_in(out, &answer, drive)
    } else {
        asked_text(out, &answer).and_then(|()| render::drive_line(out, drive))
    };
    render::exit(&answer)
}

fn ask(args: &PromoteArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Asked> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let ask = PromoteAsk {
        branch: Branch::new(&args.branch),
        component: args.component.as_ref().map(ComponentName::new),
        channel: ChannelName::new(&args.to),
        to: args
            .version
            .as_ref()
            .map_or(To::Back, |v| To::Version(Version::new(v))),
        from: args.from.as_ref().map(Version::new),
        at: now(),
    };
    promote(&binding.seams, &history, &ask)
}

/// A person's move asked, as a person reads it: the move a member signs,
/// or the channel at the version already.
fn asked_text(out: &mut dyn Write, answer: &SeamResult<Asked>) -> io::Result<()> {
    match answer {
        Err(not) => render::not(out, "", not),
        Ok(Asked::Move {
            channel,
            to,
            from,
            predecessor,
            ..
        }) => {
            match (from, predecessor) {
                (Some(from), Some(predecessor)) => writeln!(
                    out,
                    "{channel} asked from {} to {}, after {predecessor}",
                    self::moved(from),
                    self::moved(to)
                )?,
                _ => writeln!(
                    out,
                    "{channel} asked to {}, its first promotion",
                    self::moved(to)
                )?,
            }
            writeln!(
                out,
                "a member signs the move with their passkey, and timber promote --signed records it"
            )
        }
        Ok(Asked::There {
            channel,
            at,
            store: mirrored,
            ..
        }) => {
            write!(out, "{channel} is at {} already; ", self::moved(at))?;
            store(out, mirrored)
        }
    }
}

fn moved(moved: &Moved) -> String {
    format!("{} ({})", moved.version, moved.index)
}

/// How the store followed the ledger, or its own answer where it did not.
fn store(out: &mut dyn Write, store: &SeamResult<Mirrored>) -> io::Result<()> {
    let mirrored = match store {
        Ok(mirrored) => mirrored,
        Err(not) => {
            writeln!(
                out,
                "the ledger holds the move, and the store did not follow:"
            )?;
            return render::not(out, "  ", not);
        }
    };
    let name = match &mirrored.name {
        Followed::Moved { .. } => "the store followed".to_string(),
        Followed::There { .. } => "the store held it already".to_string(),
        Followed::LostRace { found, .. } => format!(
            "the store followed, moving the channel's name back from {}, where another writer had moved it",
            found
                .as_ref()
                .map_or_else(|| "nothing".to_string(), ToString::to_string)
        ),
    };
    write!(out, "{name}")?;
    if !mirrored.attached.is_empty() {
        let attached: Vec<String> = mirrored.attached.iter().map(ToString::to_string).collect();
        write!(out, ", attaching {}", attached.join(", "))?;
    }
    writeln!(out)
}

/// A promotion's answer as a person reads it, the policy's move that
/// `timber follow` makes among them.
pub(crate) fn text(out: &mut dyn Write, answer: &SeamResult<Promoted>) -> io::Result<()> {
    match answer {
        Err(not) => render::not(out, "", not),
        Ok(Promoted::Moved {
            channel,
            to,
            from,
            claim,
            predecessor,
            store: mirrored,
            ..
        }) => {
            match (from, predecessor) {
                (Some(from), Some(predecessor)) => write!(
                    out,
                    "{channel} moved from {} to {}: claim {claim} after {predecessor}; ",
                    self::moved(from),
                    self::moved(to)
                )?,
                _ => write!(
                    out,
                    "{channel} moved to {}, its first promotion: claim {claim}; ",
                    self::moved(to)
                )?,
            }
            store(out, mirrored)
        }
        Ok(Promoted::There {
            channel,
            at,
            store: mirrored,
            ..
        }) => {
            write!(out, "{channel} is at {} already; ", self::moved(at))?;
            store(out, mirrored)
        }
    }
}
