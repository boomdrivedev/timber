//! `timber publish <revision>`: a landed revision offered as a version
//! of each component it publishes
//! (publish-refuses-a-revision-that-has-not-landed,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! every-outputs-outcome-is-read-before-anything-is-offered,
//! the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed). It
//! takes no version: the core derives it. The landing's cache entries
//! are rendered into the working tree of the checkout it runs in, and a
//! repository with none is absent before the core is asked
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
//!
//! A publish offers and does nothing more: it moves no channel and tells
//! nothing to move one. Main's CI job runs `timber follow` as a step of
//! its own after it (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! the-core-starts-nothing-after-an-offer-or-a-landing,
//! a-channel-move-is-signed-by-whoever-makes-it).
//!
//! Before the components, the text says the root the publish recorded,
//! or the history it carried from the root the repository left, as the
//! core's answer carries it.

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::carry::{ChannelCarried, Rooted, VersionCarried};
use timber_core::{answer_json, publish, Ask, Publish, Published, LOCAL};
use timber_seams::{Branch, ComponentName, SeamError, SeamResult, Source};

use crate::commands::now;
use crate::{render, unsigned, Binding};

#[derive(Debug, Args)]
pub struct PublishArgs {
    /// The revision to publish, any name git reads for a commit.
    pub revision: String,
    /// The branch that landed it.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The one component to publish; by default every one the landing
    /// touched.
    #[arg(long)]
    pub component: Option<String>,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else `local`.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

pub fn run(
    args: &PublishArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let answer = ask(args, binding, at);
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let _ = if args.json {
        json(out, &answer, drive)
    } else {
        text(out, &answer).and_then(|()| render::drive_line(out, drive))
    };
    match &answer {
        Ok(publish) => render::worst(publish.components.iter().map(|(_, a)| render::exit(a))),
        Err(not) => render::code(not),
    }
}

fn ask(args: &PublishArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Publish> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let signer = binding.signer.clone().ok_or_else(unsigned)?;
    let history = binding.history(at)?;
    let tree = history.workdir().ok_or_else(|| {
        SeamError::absent(
            &Source::history(LOCAL),
            format!(
                "working tree at {}, which the landing's cache entries are rendered into",
                at.display()
            ),
        )
    })?;
    let ask = Ask {
        branch: Branch::new(&args.branch),
        revision: history.resolve(&args.revision)?,
        component: args.component.as_ref().map(ComponentName::new),
        signer,
        store: binding.store.clone(),
        tree: tree.display().to_string(),
        at: now(),
    };
    publish(&binding.seams, &history, &ask)
}

/// The answer as one JSON document: the publish's, in the core's one
/// form.
fn json(
    out: &mut dyn Write,
    answer: &SeamResult<Publish>,
    drive: Option<&weir_resident::store::DriveId>,
) -> io::Result<()> {
    let mut value = answer_json(answer);
    render::in_drive(&mut value, drive);
    render::document(out, &value)
}

/// The root a publish recorded, or the history it carried, before its
/// components: a line per version the root left did not hold and per
/// channel whose name the carry made.
fn root(out: &mut dyn Write, rooted: &Rooted) -> io::Result<()> {
    let carried = match rooted {
        Rooted::Recorded { root } => return writeln!(out, "recorded the root {root}"),
        Rooted::Carried(carried) => carried,
    };
    let versions = carried
        .versions
        .iter()
        .filter(|v| v.carried != VersionCarried::NotHeld)
        .count();
    writeln!(
        out,
        "carried {}'s history to {}: {versions} versions, {} channels",
        carried.from,
        carried.to,
        carried.channels.len()
    )?;
    for version in &carried.versions {
        if version.carried == VersionCarried::NotHeld {
            writeln!(
                out,
                "  {} passed over: {} does not hold it",
                version.name, carried.from
            )?;
        }
    }
    for channel in &carried.channels {
        if channel.name == ChannelCarried::Made {
            writeln!(
                out,
                "  {} made at {}, its head {}",
                channel.channel, channel.index, channel.head
            )?;
        }
    }
    Ok(())
}

fn text(out: &mut dyn Write, answer: &SeamResult<Publish>) -> io::Result<()> {
    let publish = match answer {
        Ok(publish) => publish,
        Err(not) => return render::not(out, "", not),
    };
    if let Some(rooted) = &publish.rooted {
        root(out, rooted)?;
    }
    if publish.components.is_empty() {
        writeln!(out, "no component was touched since its last release")?;
    }
    for (component, answer) in &publish.components {
        match answer {
            Ok(Published::Version {
                version,
                tag,
                revision,
                index,
                artifacts,
                notes,
                ..
            }) => {
                writeln!(
                    out,
                    "{component} {version} ({tag}) from {revision}: index {index}"
                )?;
                for artifact in artifacts {
                    writeln!(
                        out,
                        "  {} {} {}, named {}, from {} by build {}",
                        artifact.ecosystem,
                        artifact.name,
                        artifact.digest,
                        artifact.store_name,
                        artifact.output,
                        artifact.build
                    )?;
                    for claim in &artifact.claims {
                        writeln!(
                            out,
                            "    {} by {}, envelope {}",
                            claim.kind, claim.signer, claim.envelope
                        )?;
                    }
                }
                if let Some(notes) = notes {
                    writeln!(out, "  notes {}", notes.digest)?;
                    for claim in &notes.claims {
                        writeln!(
                            out,
                            "    {} by {}, envelope {}",
                            claim.kind, claim.signer, claim.envelope
                        )?;
                    }
                    for line in notes.text.lines() {
                        writeln!(out, "{}", format!("    {line}").trim_end())?;
                    }
                }
            }
            Ok(Published::Unchanged { last, .. }) => match last {
                Some(last) => writeln!(out, "{component} unchanged since {last}")?,
                None => writeln!(out, "{component} unchanged, and never released")?,
            },
            Err(not) => {
                writeln!(out, "{component}:")?;
                render::not(out, "  ", not)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use timber_core::carry::{Carried, CarriedChannel, CarriedVersion, Marked};
    use timber_seams::{ChannelId, ChannelName, Digest, Name, RepositoryName};

    use super::*;

    fn root(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    fn printed(rooted: Rooted) -> String {
        let publish = Publish {
            rooted: Some(rooted),
            policy: Ok(timber_seams::DeclaredPolicy {
                branch: Branch::new("main"),
                revision: timber_seams::Revision::new("4f2a9c1"),
                environments: vec![],
                channels: vec![],
            }),
            components: vec![],
        };
        let mut out = Vec::new();
        text(&mut out, &Ok(publish)).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn the_text_says_the_root_recorded() {
        let text = printed(Rooted::Recorded {
            root: root("acme", "site"),
        });
        assert_eq!(
            text,
            "recorded the root acme/site\nno component was touched since its last release\n"
        );
    }

    #[test]
    fn the_text_says_the_history_carried() {
        let (head, index) = (Digest::of(b"the head"), Digest::of(b"v1.2.0's index"));
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        let text = printed(Rooted::Carried(Carried {
            from: root("acme", "app"),
            to: root("acme", "site"),
            mark: Marked::Made,
            versions: vec![
                CarriedVersion {
                    name: Name::new("v1.0.0"),
                    carried: VersionCarried::NotHeld,
                },
                CarriedVersion {
                    name: Name::new("v1.1.0"),
                    carried: VersionCarried::HeldAlready,
                },
                CarriedVersion {
                    name: Name::new("v1.2.0"),
                    carried: VersionCarried::Copied,
                },
            ],
            channels: vec![
                CarriedChannel {
                    channel: beta,
                    head: head.clone(),
                    index: index.clone(),
                    name: ChannelCarried::Made,
                },
                CarriedChannel {
                    channel: stable,
                    head: head.clone(),
                    index: index.clone(),
                    name: ChannelCarried::HeldAlready,
                },
            ],
        }));
        assert_eq!(
            text,
            format!(
                "carried acme/app's history to acme/site: 2 versions, 2 channels\n\
                 \x20 v1.0.0 passed over: acme/app does not hold it\n\
                 \x20 beta made at {index}, its head {head}\n\
                 no component was touched since its last release\n"
            )
        );
    }
}
