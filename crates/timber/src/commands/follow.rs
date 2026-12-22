//! `timber follow [<version>]`: the policy's move, which main's CI job
//! runs as a step of its own after its publish
//! (a-channel-move-is-signed-by-whoever-makes-it,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing). Given a
//! version, each channel of its component that follows each publish moved
//! to it; given none, each channel an `after` makes moved to what its
//! installations last reported
//! (an-after-channel-moves-only-to-what-every-environment-last-reported),
//! and each auto channel bound to another moved to the newest version its
//! bound channel held whose requirements hold
//! (stable-moves-once-every-requirement-of-its-policy-holds). A channel
//! wanting a requirement that may yet hold waits, its line naming the
//! version and the requirement, a soak with the time it ran, or each check
//! not met as missing or failed, and it exits 0 for it as for one moved,
//! there already or held.
//! Each move is signed by the host's signer, which the channel's policy
//! must name among its promoters. It takes no channel and computes no
//! channel, signer or version of its own, and reads the moment of the
//! act from the clock and hands it to the core, which reads none.

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use serde::Serialize;
use timber_core::after::{follow, After, FollowAsk, Follows};
use timber_core::{follow_publish, FollowPublish, PublishFollowed};
use timber_seams::{Branch, ChannelId, ComponentName, SeamError, SeamResult, Version};

use crate::commands::{now, promote};
use crate::{render, unsigned, Binding};

#[derive(Debug, Args)]
pub struct FollowArgs {
    /// The version a publish offered, bare of its component's prefix;
    /// with none, each channel an `after` makes follows what its
    /// installations last reported, and each auto channel bound to another
    /// moves to the newest version its bound channel held whose
    /// requirements hold, or waits on them.
    pub version: Option<String>,
    /// The component the version is of, or whose channels follow the
    /// reports; needed only where more than one is declared.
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

/// The core's answer: the policy's move on a publish, or on the reports
/// and the requirements.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(super) enum Followed {
    Publish(PublishFollowed),
    Reports(Follows),
}

impl Followed {
    fn channels(&self) -> &[(ChannelId, SeamResult<After>)] {
        match self {
            Followed::Publish(publish) => &publish.channels,
            Followed::Reports(reports) => &reports.channels,
        }
    }
}

pub fn run(
    args: &FollowArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let answer = ask(args, binding, at);
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let _ = if args.json {
        render::json_in(out, &answer, drive)
    } else {
        text(out, &answer).and_then(|()| render::drive_line(out, drive))
    };
    match &answer {
        Ok(followed) => render::worst(
            followed
                .channels()
                .iter()
                .map(|(_, answer)| render::exit(answer)),
        ),
        Err(not) => render::code(not),
    }
}

fn ask(args: &FollowArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Followed> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let signer = binding.signer.clone().ok_or_else(unsigned)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let component = args.component.as_ref().map(ComponentName::new);
    match &args.version {
        Some(version) => follow_publish(
            &binding.seams,
            &history,
            &FollowPublish {
                branch,
                component,
                version: Version::new(version),
                signer,
                at: now(),
            },
        )
        .map(Followed::Publish),
        None => follow(
            &binding.seams,
            &history,
            &FollowAsk {
                branch,
                component,
                signer,
                at: now(),
            },
        )
        .map(Followed::Reports),
    }
}

/// `not`'s lines as one, for a part of a channel's line.
fn one_line(not: &SeamError) -> io::Result<String> {
    let mut words = Vec::new();
    render::not(&mut words, "", not)?;
    Ok(String::from_utf8_lossy(&words)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" "))
}

/// The answer as a person reads it: where the move was made, a line for
/// each channel in the core's order, moved or there as a promotion prints
/// it, held naming each installation and what it last reported, waiting
/// as `<channel> waits for <version> (<index>): <requirement>`, a soak
/// ending `, which ran <time>` or `, which no report started`, each check
/// not met named with its standing in place of one requirement, or its own
/// answer with the source's words unchanged; an answer made before any
/// channel printed whole (absent-refused-and-unreadable-are-three-answers).
pub(super) fn text(out: &mut dyn Write, answer: &SeamResult<Followed>) -> io::Result<()> {
    let followed = match answer {
        Ok(followed) => followed,
        Err(not) => return render::not(out, "", not),
    };
    match followed {
        Followed::Publish(publish) => writeln!(
            out,
            "{} {} ({}) from {}, the policy read at {}:",
            publish.component, publish.version, publish.index, publish.revision, publish.policy_at
        )?,
        Followed::Reports(_) => writeln!(out, "the reports:")?,
    }
    if followed.channels().is_empty() {
        return writeln!(out, "  no channel follows");
    }
    for (channel, answer) in followed.channels() {
        match answer {
            Ok(After::Promoted(promoted)) => {
                write!(out, "  ")?;
                promote::text(out, &Ok(promoted.clone()))?;
            }
            Ok(After::Waits(waits)) => writeln!(out, "  {channel} {waits}")?,
            Ok(After::Held { reports }) => {
                let each: Vec<String> = reports
                    .iter()
                    .map(|(installation, newest)| match newest {
                        Ok(n) => Ok(format!(
                            "{installation} last reported {} ({})",
                            n.report.version, n.report.index
                        )),
                        Err(not) => one_line(not).map(|words| format!("{installation}: {words}")),
                    })
                    .collect::<io::Result<_>>()?;
                writeln!(
                    out,
                    "  {channel} held, its installations not at one index: {}",
                    each.join("; ")
                )?;
            }
            Err(not) => {
                writeln!(out, "  {channel}:")?;
                render::not(out, "    ", not)?;
            }
        }
    }
    Ok(())
}
