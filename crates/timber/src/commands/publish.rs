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
//! core's answer carries it; then, where the store moved, the store left,
//! the store bound and how many cache entries it carried and found held
//! already, with a line for each the store left did not hold
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store);
//! then the policy it handed the drive store, by its
//! revision and how many installations and channels it declares, or why
//! it handed none (timbers-records-are-events-of-its-store-for-each-drive).
//! The exit is the worst of the components' answers and the policy's.

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::carry::{ChannelCarried, Rooted, VersionCarried};
use timber_core::{answer_json, publish, Ask, Moved, MovedEntry, Publish, Published, LOCAL};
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
    exit(&answer)
}

/// The exit of a publish: the worst of its components' answers and its
/// policy's, or its whole refusal's.
fn exit(answer: &SeamResult<Publish>) -> i32 {
    match answer {
        Ok(publish) => render::worst(
            publish
                .components
                .iter()
                .map(|(_, a)| render::exit(a))
                .chain(std::iter::once(render::exit(&publish.policy))),
        ),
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

/// The move of the store a publish read: the store left, the store
/// bound and how many entries were carried and held already, then a line
/// per entry the store left did not hold.
fn moved(out: &mut dyn Write, moved: &Moved) -> io::Result<()> {
    let (carried, held) = moved.counts();
    writeln!(
        out,
        "carried the cache from {} to {}: {carried} carried, {held} held already",
        moved.from.profile, moved.to.profile
    )?;
    for (build, entry) in &moved.entries {
        if *entry == MovedEntry::NotHeld {
            writeln!(out, "  {build} not held in {}", moved.from.profile)?;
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
    if let Some(carried) = &publish.moved {
        moved(out, carried)?;
    }
    match &publish.policy {
        Ok(policy) => writeln!(
            out,
            "policy at {}: {} installations, {} channels",
            policy.revision,
            policy.installations.len(),
            policy.channels.len()
        )?,
        Err(not) => {
            writeln!(out, "policy:")?;
            render::not(out, "  ", not)?;
        }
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
                link,
                artifacts,
                notes,
                ..
            }) => {
                writeln!(
                    out,
                    "{component} {version} ({tag}) from {revision}: index {index}"
                )?;
                // The link to its landing beside the index, before its
                // artifacts (every-publish-signs-a-link-to-its-landing).
                writeln!(out, "  link by {}, envelope {}", link.signer, link.envelope)?;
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
    use timber_seams::{
        ChannelId, ChannelName, DeclaredPolicy, Digest, InstallationName, Name, PolicyChannel,
        PolicyInstallation, RepositoryName, Revision, Seam,
    };

    use super::*;

    fn root(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    /// A policy of `4f2a9c1` declaring nothing.
    fn nothing() -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            installations: vec![],
            channels: vec![],
        }
    }

    fn written(publish: Publish) -> String {
        let mut out = Vec::new();
        text(&mut out, &Ok(publish)).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn printed(rooted: Rooted) -> String {
        written(Publish {
            rooted: Some(rooted),
            moved: None,
            policy: Ok(nothing()),
            components: vec![],
        })
    }

    /// `lib`, unchanged since `lib-v0.1.0`.
    fn unchanged() -> (ComponentName, SeamResult<Published>) {
        (
            ComponentName::new("lib"),
            Ok(Published::Unchanged {
                component: ComponentName::new("lib"),
                last: Some("lib-v0.1.0".into()),
            }),
        )
    }

    #[test]
    fn the_text_names_each_versions_link_beneath_its_line() {
        let index = Digest::of(b"0.2.0's index");
        let link = timber_core::Attached {
            kind: timber_seams::ClaimKind::Link,
            signer: timber_seams::SignerId::new("main"),
            envelope: Digest::of(b"the link's envelope"),
            on: index.clone(),
        };
        let artifact = timber_core::PublishedArtifact {
            digest: Digest::of(b"lib's artifact"),
            bytes: Digest::of(b"lib's bytes"),
            ecosystem: timber_seams::Ecosystem::new("cargo"),
            name: timber_seams::EcosystemName::new("lib"),
            store_name: Name::new("artifact/cargo/lib@0.2.0"),
            output: timber_seams::OutputName::new("lib-pack"),
            build: timber_seams::BuildId::new("b7e1"),
            same_again: true,
            claims: vec![timber_core::Attached {
                kind: timber_seams::ClaimKind::Provenance,
                signer: timber_seams::SignerId::new("main"),
                envelope: Digest::of(b"the provenance's envelope"),
                on: Digest::of(b"lib's artifact"),
            }],
        };
        let published = Published::Version {
            component: ComponentName::new("lib"),
            version: timber_seams::Version::new("0.2.0"),
            tag: "lib-v0.2.0".into(),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: index.clone(),
            link: link.clone(),
            artifacts: vec![artifact.clone()],
            notes: None,
            store: Source::new(Seam::Store, "layout, /srv/timber"),
        };
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            components: vec![(ComponentName::new("lib"), Ok(published))],
        };
        let lines: Vec<String> = written(publish.clone())
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(
            lines[1..4],
            [
                format!("lib 0.2.0 (lib-v0.2.0) from 4f2a9c1: index {index}"),
                format!("  link by main, envelope {}", link.envelope),
                format!(
                    "  cargo lib {}, named artifact/cargo/lib@0.2.0, from lib-pack by build b7e1",
                    artifact.digest
                ),
            ],
            "{lines:?}"
        );
        let json = answer_json(&Ok(publish));
        assert_eq!(
            json["value"]["components"][0]["value"]["link"],
            serde_json::to_value(&link).unwrap(),
            "{json}"
        );
        assert_eq!(
            json["value"]["components"][0]["value"]["link"]["kind"], "link",
            "{json}"
        );
    }

    #[test]
    fn the_text_names_the_policy_before_the_components() {
        let installation = |name: &str| PolicyInstallation {
            component: ComponentName::new("lib"),
            installation: InstallationName::new(name),
            channel: ChannelName::new("beta"),
            applied_by: None,
            address: None,
        };
        let channel = |name: &str| PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new(name),
            bound_to: None,
            after: vec![],
            policy: None,
            require: vec![],
            approvers: vec![],
        };
        let policy = DeclaredPolicy {
            installations: vec![installation("srv"), installation("web")],
            channels: vec![channel("beta"), channel("eu"), channel("stable")],
            ..nothing()
        };
        let publish = Publish {
            rooted: Some(Rooted::Recorded {
                root: root("acme", "site"),
            }),
            moved: None,
            policy: Ok(policy.clone()),
            components: vec![unchanged()],
        };
        assert_eq!(
            written(publish.clone()),
            "recorded the root acme/site\n\
             policy at 4f2a9c1: 2 installations, 3 channels\n\
             lib unchanged since lib-v0.1.0\n"
        );
        let json = answer_json(&Ok(publish.clone()));
        assert_eq!(json["value"]["policy"], answer_json(&Ok(policy)), "{json}");
        assert_eq!(exit(&Ok(publish)), render::exit::<()>(&Ok(())));
    }

    #[test]
    fn a_policy_that_cannot_be_read_prints_its_words_and_exits_unreadable() {
        let unreadable = SeamError::unreadable(
            &Source::new(Seam::Policy, "file"),
            "the installations",
            Some("bad table".into()),
        );
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Err(unreadable.clone()),
            components: vec![unchanged()],
        };
        let text = written(publish.clone());
        let mut beneath = Vec::new();
        render::not(&mut beneath, "  ", &unreadable).unwrap();
        assert_eq!(
            text,
            format!(
                "policy:\n{}lib unchanged since lib-v0.1.0\n",
                String::from_utf8(beneath).unwrap()
            )
        );
        assert!(text.contains("bad table"), "{text}");
        assert_eq!(exit(&Ok(publish)), render::code(&unreadable));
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
                 policy at 4f2a9c1: 0 installations, 0 channels\n\
                 no component was touched since its last release\n"
            )
        );
    }

    /// A publish carries two entries, and one is not held in the store
    /// left: the text names both stores, two entries carried, and the
    /// build identity the store left did not hold, before the policy; and
    /// the JSON carries the move as `moved`.
    #[test]
    fn publish_text_names_the_cache_it_carried() {
        let from = Source::new(Seam::Store, "registry ghcr.io/acme");
        let to = Source::new(Seam::Store, "registry registry.timber.dev/acme");
        let carried = |what: &[u8]| MovedEntry::Carried {
            digest: Digest::of(what),
        };
        let publish = Publish {
            rooted: None,
            moved: Some(Moved {
                from,
                to,
                entries: vec![
                    (
                        timber_seams::BuildId::new("lib-docs@4f2a9c1"),
                        carried(b"docs"),
                    ),
                    (
                        timber_seams::BuildId::new("lib-pack@4f2a9c1"),
                        carried(b"pack"),
                    ),
                    (
                        timber_seams::BuildId::new("site@4f2a9c1"),
                        MovedEntry::NotHeld,
                    ),
                ],
            }),
            policy: Ok(nothing()),
            components: vec![unchanged()],
        };
        assert_eq!(
            written(publish.clone()),
            "carried the cache from registry ghcr.io/acme to registry registry.timber.dev/acme: \
             2 carried, 0 held already\n\
             \x20 site@4f2a9c1 not held in registry ghcr.io/acme\n\
             policy at 4f2a9c1: 0 installations, 0 channels\n\
             lib unchanged since lib-v0.1.0\n"
        );
        let json = answer_json(&Ok(publish));
        assert_eq!(
            json["value"]["moved"]["entries"][2],
            serde_json::json!({ "build": "site@4f2a9c1", "entry": "not_held" }),
            "{json}"
        );
    }
}
