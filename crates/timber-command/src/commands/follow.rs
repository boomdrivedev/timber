//! `timber follow [<version>]`: the policy's move, which a host that
//! signs as one of a channel's promoters, a computer or a workflow, runs as
//! a step of its own after a publish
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
//! The policy is the branch's newest landing's, whatever the checkout's own
//! branch holds. Where the landing's remote does not answer, the move goes on
//! by the newest one known here and says as of when ([`asked::newest`]).
//! Each move is signed by the host's signer, which the channel's policy
//! must name among its promoters. It takes no channel and computes no
//! channel, signer or version of its own, and reads the moment of the
//! act from the clock and hands it to the core, which reads none.

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::after::{follow_at, After, FollowAsk};
use timber_core::release::Followed;
use timber_core::{follow_publish_at, FollowPublish};
use timber_seams::{Branch, ComponentName, SeamError, SeamResult, Version};

use crate::commands::asked::{self, Moves};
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
    /// The branch whose newest landing holds the policy; another than the
    /// default one moves its own channel alone.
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
    args: &FollowArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let mut said = Vec::new();
    let answer = ask(args, binding, at, &mut said);
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    if answer.is_ok() {
        said.extend(left_out(binding, at, &args.branch));
    }
    let warnings = [said, render::warnings_of(binding)].concat();
    let _ = if args.json {
        render::json_warned(out, &answer, drive, &warnings)
    } else {
        text(out, &answer)
            .and_then(|()| render::warning_lines(out, &warnings))
            .and_then(|()| render::drive_line(out, drive))
    };
    match &answer {
        Ok(followed) => exit(followed),
        Err(not) => render::code(not),
    }
}

/// The channels of `branch`'s policy that nothing moves, and which branch decides,
/// where a publish or a move of it says so ([`timber_core::follow::left_out`]).
pub(super) fn left_out(binding: &SeamResult<Binding>, at: &Path, branch: &str) -> Option<String> {
    let binding = binding.as_ref().ok()?;
    let history = binding.history(at).ok()?;
    timber_core::follow::left_out(&binding.seams, &history, &Branch::new(branch))
}

/// The exit of a move that answered: the worst of its channels' answers.
pub(super) fn exit(followed: &Followed) -> i32 {
    let answers = followed.channels().iter();
    render::worst(answers.map(|(_, answer)| render::exit(answer)))
}

/// The move that `args` ask, and to `said` as of when its policy is known,
/// where the landing's remote does not answer.
fn ask(
    args: &FollowArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    said: &mut Vec<String>,
) -> SeamResult<Followed> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let signer = binding.signer.clone().ok_or_else(unsigned)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let component = args.component.as_ref().map(ComponentName::new);
    let version = args.version.as_ref().map(Version::new);
    let newest = asked::newest(binding, &history, &branch, said);
    if let Ok(landed) = &newest {
        let moves = Moves {
            component: component.as_ref(),
            version: version.as_ref(),
            policy_at: Some(landed.revision()),
            ..Moves::default()
        };
        asked::moves(binding, &history, &branch, moves)?;
    }
    match version {
        Some(version) => follow_publish_at(
            &binding.seams,
            &history,
            &FollowPublish {
                branch,
                component,
                version,
                signer,
                at: now(),
            },
            newest,
        )
        .map(Followed::Publish),
        None => follow_at(
            &binding.seams,
            &history,
            &FollowAsk {
                branch,
                component,
                signer,
                at: now(),
            },
            newest,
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
    match answer {
        Ok(followed) => followed_text(out, "the reports", followed),
        Err(not) => render::not(out, "", not),
    }
}

/// A move that answered, as [`text`] says, a move on the reports and the
/// requirements headed `reports`.
pub(super) fn followed_text(
    out: &mut dyn Write,
    reports: &str,
    followed: &Followed,
) -> io::Result<()> {
    match followed {
        Followed::Publish(publish) => writeln!(
            out,
            "{} {} ({}) from {}, the policy read at {}:",
            publish.component, publish.version, publish.index, publish.revision, publish.policy_at
        )?,
        Followed::Reports(_) => writeln!(out, "{reports}:")?,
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
            Ok(After::Waits {
                waits,
                unknown_keys,
            }) => {
                writeln!(out, "  {channel} {waits}")?;
                render::left_out(out, "    ", unknown_keys)?;
            }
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

#[cfg(test)]
mod tests {
    use timber_core::{Follows, Promoted, PublishFollowed};
    use timber_seams::{ChannelId, ChannelName, Digest, Moved, Revision, Source, UnknownKey};

    use super::*;

    /// `stable` of `lib` there already, `keys` left out of its counted
    /// policy: the move on a publish and the move on the reports, each as
    /// text and as JSON.
    fn printed(keys: &[UnknownKey]) -> Vec<(String, serde_json::Value)> {
        let index = Digest::of(b"the index");
        let channels = || {
            let stable = ChannelName::new("stable");
            let there = Promoted::There {
                channel: stable.clone(),
                component: ComponentName::new("lib"),
                at: Moved {
                    version: Version::new("0.1.0"),
                    index: index.clone(),
                },
                store: Err(SeamError::absent(
                    &Source::new(timber_seams::Seam::Store, "store"),
                    "the store",
                )),
                waits: None,
                unknown_keys: keys.to_vec(),
                stands: None,
            };
            let id = ChannelId::new(Some(ComponentName::new("lib")), stable);
            vec![(id, Ok(After::Promoted(there)))]
        };
        let publish = Followed::Publish(PublishFollowed {
            component: ComponentName::new("lib"),
            version: Version::new("0.1.0"),
            index: index.clone(),
            revision: Revision::new("a1"),
            policy_at: Revision::new("b2"),
            channels: channels(),
        });
        let reports = Followed::Reports(Follows {
            channels: channels(),
        });
        [publish, reports]
            .into_iter()
            .map(|followed| {
                let json = serde_json::to_value(&followed).unwrap();
                let mut out = Vec::new();
                text(&mut out, &Ok(followed)).unwrap();
                (String::from_utf8(out).unwrap(), json)
            })
            .collect()
    }

    /// Both moves of `timber follow` name the key in their text and in
    /// their JSON.
    #[test]
    fn unknown_key_answer_of_a_follow_names_the_key() {
        let key = UnknownKey {
            revision: Revision::new("a1"),
            table: Some("[channels.stable]".into()),
            key: "aprovers".into(),
            instead: Some("approvers".into()),
        };
        let line = "  left out of the policy at a1: [channels.stable] aprovers, which timber \
                    does not know (approvers is the closest)";
        for (text, json) in printed(std::slice::from_ref(&key)) {
            assert_eq!(text.lines().filter(|l| *l == line).count(), 1, "{text}");
            let told = &json["channels"][0]["value"]["unknown_keys"];
            assert_eq!(*told, serde_json::json!([key]), "{json}");
        }
    }

    /// With no key left out, neither has a line or a field for one.
    #[test]
    fn unknown_key_answer_of_a_follow_with_none_says_nothing() {
        for (text, json) in printed(&[]) {
            assert!(!text.contains("left out"), "{text}");
            let value = &json["channels"][0]["value"];
            assert_eq!(value["promoted"], "there", "{json}");
            assert_eq!(value.get("unknown_keys"), None, "{json}");
        }
    }
}
