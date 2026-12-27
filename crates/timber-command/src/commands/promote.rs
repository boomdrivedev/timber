//! `timber promote <version> --to <channel>`: a person's move of a channel
//! to a version of its component asked, checked as every check checks it
//! but for its signature, and answered for a member to sign on their own
//! device, nothing signed or appended
//! (a-yes-that-moves-a-channel-is-the-members-signed-ask); `--back` asks
//! the move to the version its head moved from (offering-is-never-trusting,
//! a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-channel-is-its-component-and-its-name,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head).
//!
//! `timber promote --signed <path>` records the move a member signed: the
//! file a Sigstore bundle holding the member's signed move as a DSSE
//! envelope, read into an envelope whose one signature carries the
//! bundle's verification material and names the member its certificate's
//! passkey extension names, read with no verifying, since the name decides
//! nothing at any check; the core checks it as every check does and
//! appends it as made, and nothing countersigns it
//! (a-yes-that-moves-a-channel-is-the-members-signed-ask,
//! timber-signs-only-what-its-own-party-observed). It reads the asker's
//! time from the clock and hands it to the core, which reads none.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{ArgGroup, Args};
use timber_core::{
    promote, record_signed, Asked, Followed, Mirrored, PromoteAsk, Promoted, RecordAsk, To,
};
use timber_seams::{
    Branch, ChannelName, Claim, ComponentName, Envelope, Moved, Promotion, SeamError, SeamResult,
    SignerId, Version,
};

use crate::commands::asked::{self, Moves};
use crate::commands::bundle::{member_of, read_bundle};
use crate::commands::now;
use crate::{render, Binding};

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("where").required(true).args(["version", "back", "signed"])))]
pub struct PromoteArgs {
    /// The version to promote, bare of its component's prefix.
    #[arg(conflicts_with = "back")]
    pub version: Option<String>,
    /// The channel to move.
    #[arg(long, required_unless_present = "signed")]
    pub to: Option<String>,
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
    /// Record the move a member signed: a Sigstore bundle holding the
    /// signed move the ask answered as a DSSE envelope.
    #[arg(long, conflicts_with_all = ["version", "to", "back", "from", "component"])]
    pub signed: Option<PathBuf>,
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
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    if let Some(path) = &args.signed {
        let read = read_bundle(path);
        let member = read.as_ref().ok().map(member_of);
        let answer = read.and_then(|envelope| record(args, binding, at, envelope));
        let _ = if args.json {
            render::json_in(out, &answer, drive)
        } else {
            text_signed(out, &answer, member.as_ref()).and_then(|()| render::drive_line(out, drive))
        };
        return render::exit(&answer);
    }
    let answer = ask(args, binding, at);
    let _ = if args.json {
        render::json_in(out, &answer, drive)
    } else {
        asked_text(out, &answer).and_then(|()| render::drive_line(out, drive))
    };
    render::exit(&answer)
}

/// The move a member signed, `envelope`, recorded on the branch `args`
/// names.
fn record(
    args: &PromoteArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    envelope: Envelope,
) -> SeamResult<Promoted> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    // One that holds no move is the core's to refuse.
    if let Some(signed) = Claim::from_envelope(&envelope).and_then(|c| Promotion::of(&c)) {
        let moves = Moves {
            component: Some(&signed.component),
            channel: Some(&signed.channel),
            version: Some(&signed.to.version),
        };
        asked::moves(binding, &history, &branch, moves)?;
    }
    record_signed(
        &binding.seams,
        &history,
        &RecordAsk {
            branch,
            envelope,
            at: now(),
        },
    )
}

fn ask(args: &PromoteArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Asked> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let ask = PromoteAsk {
        branch: Branch::new(&args.branch),
        component: args.component.as_ref().map(ComponentName::new),
        channel: ChannelName::new(args.to.as_deref().unwrap_or_default()),
        to: args
            .version
            .as_ref()
            .map_or(To::Back, |v| To::Version(Version::new(v))),
        from: args.from.as_ref().map(Version::new),
        at: now(),
    };
    let moves = Moves {
        component: ask.component.as_ref(),
        channel: Some(&ask.channel),
        version: match &ask.to {
            To::Version(version) => Some(version),
            To::Back => None,
        },
    };
    asked::moves(binding, &history, &ask.branch, moves)?;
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
            policy,
            waits,
            unknown_keys,
            ..
        }) => {
            match (from, predecessor) {
                (Some(from), Some(predecessor)) => writeln!(
                    out,
                    "{channel} asked from {} to {}, after {predecessor}, under the policy at {}",
                    self::moved(from),
                    self::moved(to),
                    policy.revision
                )?,
                _ => writeln!(
                    out,
                    "{channel} asked to {}, its first promotion, under the policy at {}",
                    self::moved(to),
                    policy.revision
                )?,
            }
            if let Some(waits) = waits {
                render::waits(out, "  ", channel, waits)?;
            }
            render::left_out(out, "  ", unknown_keys)?;
            writeln!(
                out,
                "a member signs the move with their passkey, and timber promote --signed records it"
            )
        }
        Ok(Asked::There {
            channel,
            at,
            store: mirrored,
            waits,
            unknown_keys,
            ..
        }) => {
            write!(out, "{channel} is at {} already; ", self::moved(at))?;
            store(out, mirrored)?;
            if let Some(waits) = waits {
                render::waits(out, "  ", channel, waits)?;
            }
            render::left_out(out, "  ", unknown_keys)
        }
    }
}

fn moved(moved: &Moved) -> String {
    format!("{} ({})", moved.version, moved.index)
}

/// How the store followed the promotion chain, or its own answer where it
/// did not.
fn store(out: &mut dyn Write, store: &SeamResult<Mirrored>) -> io::Result<()> {
    let mirrored = match store {
        Ok(mirrored) => mirrored,
        Err(not) => {
            writeln!(
                out,
                "the promotion chain holds the move, and the store did not follow:"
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
    text_signed(out, answer, None)
}

/// [`text`], naming `member` as who signed a move it recorded where given.
fn text_signed(
    out: &mut dyn Write,
    answer: &SeamResult<Promoted>,
    member: Option<&SignerId>,
) -> io::Result<()> {
    let by = member.map_or_else(String::new, |m| format!(", signed by {m}"));
    match answer {
        Err(not) => render::not(out, "", not),
        Ok(Promoted::Moved {
            channel,
            to,
            from,
            claim,
            predecessor,
            store: mirrored,
            waits,
            unknown_keys,
            ..
        }) => {
            match (from, predecessor) {
                (Some(from), Some(predecessor)) => write!(
                    out,
                    "{channel} moved from {} to {}: claim {claim} after {predecessor}{by}; ",
                    self::moved(from),
                    self::moved(to)
                )?,
                _ => write!(
                    out,
                    "{channel} moved to {}, its first promotion: claim {claim}{by}; ",
                    self::moved(to)
                )?,
            }
            store(out, mirrored)?;
            if let Some(waits) = waits {
                render::waits(out, "  ", channel, waits)?;
            }
            render::left_out(out, "  ", unknown_keys)
        }
        Ok(Promoted::There {
            channel,
            at,
            store: mirrored,
            waits,
            unknown_keys,
            ..
        }) => {
            write!(out, "{channel} is at {} already; ", self::moved(at))?;
            store(out, mirrored)?;
            if let Some(waits) = waits {
                render::waits(out, "  ", channel, waits)?;
            }
            render::left_out(out, "  ", unknown_keys)
        }
    }
}
