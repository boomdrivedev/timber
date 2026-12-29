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
//! nothing to move one. A host that signs as one of a channel's promoters
//! runs `timber follow` as a step of its own after it (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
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
//! it handed none (timbers-records-are-events-of-its-store-for-each-drive);
//! then, where the landing named the revision whose gate judged it, that
//! revision, whose declarations the landing is published under, or the
//! policy file it lacks, or why the declarations were not read
//! (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
//! Beneath each version's line it says whether the version holds a change
//! of its own and each version it took, and, where one could not be read
//! or the index names no cause, why and what follows
//! (each-version-carries-the-path-of-what-caused-it).
//! The exit is the worst of the components' answers, the policy's and the
//! declarations'; a revision that declares no component fails nothing.

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use ssh_key::rand_core::{OsRng, RngCore as _};
use timber_core::carry::{ChannelCarried, Rooted, VersionCarried};
use timber_core::{
    answer_json, publish, Ask, DeclaredAt, Declares, Moved, MovedEntry, Publish, Published, Said,
    Unsaid, LOCAL,
};
use timber_seams::{printable, Branch, ComponentName, Mark, Seam, SeamError, SeamResult, Source};

use crate::commands::{asked, now};
use crate::{render, unsigned, visibility, Binding};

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
    let _ = rendered(
        out,
        args.json,
        &answer,
        drive,
        &render::warnings_of(binding),
    );
    exit(&answer)
}

/// The answer as text or as one JSON document, with the words of each
/// store's head its writes left out of the ledger.
fn rendered(
    out: &mut dyn Write,
    json_wanted: bool,
    answer: &SeamResult<Publish>,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    if json_wanted {
        json(out, answer, drive, warnings)
    } else {
        text(out, answer)
            .and_then(|()| render::warning_lines(out, warnings))
            .and_then(|()| render::drive_line(out, drive))
    }
}

/// The exit of a publish: the worst of its components' answers, its
/// policy's and its declarations', or its whole refusal's.
fn exit(answer: &SeamResult<Publish>) -> i32 {
    match answer {
        Ok(publish) => render::worst(
            publish
                .components
                .iter()
                .map(|(_, a)| render::exit(a))
                .chain([
                    render::exit(&publish.policy),
                    render::exit(&publish.declarations),
                ]),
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
    let branch = Branch::new(&args.branch);
    let revision = history.resolve(&args.revision)?;
    let component = args.component.as_ref().map(ComponentName::new);
    asked::publish(binding, &history, &branch, &revision, component.as_ref())?;
    let ask = Ask {
        visibility: visibility::read(&history, &branch),
        drive: args.drive.clone(),
        fresh_mark: fresh_mark()?,
        branch,
        revision,
        component,
        signer,
        store: binding.store.clone(),
        tree: tree.display().to_string(),
        at: now(),
    };
    publish(&binding.seams, &history, &ask)
}

/// Digits of the system's random source, which the mark of a component
/// with none is made from.
fn fresh_mark() -> SeamResult<Mark> {
    let mut digits = [0; 16];
    OsRng.try_fill_bytes(&mut digits).map_err(|not| {
        SeamError::unreadable(
            &Source::new(Seam::Host, "random source"),
            "random digits for a component's mark",
            Some(not.to_string()),
        )
    })?;
    Ok(Mark::of(digits))
}

/// The answer as one JSON document: the publish's, in the core's one
/// form.
fn json(
    out: &mut dyn Write,
    answer: &SeamResult<Publish>,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    let mut value = answer_json(answer);
    render::in_drive(&mut value, drive);
    render::with_warnings(&mut value, warnings);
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

/// The declarations a landing was published under: one line where its
/// landing named the revision whose gate judged it, none where it named
/// none, or why they were not read.
fn declarations(out: &mut dyn Write, answer: &SeamResult<DeclaredAt>) -> io::Result<()> {
    match answer {
        Ok(DeclaredAt {
            revision,
            declares: Declares::Lacks(file),
            ..
        }) => writeln!(out, "{revision} holds no {file}: no component declared"),
        Ok(at) if at.named => writeln!(
            out,
            "declarations at {}, whose gate judged {}",
            at.revision, at.landed
        ),
        Ok(_) => Ok(()),
        Err(not) => {
            writeln!(out, "declarations:")?;
            render::not(out, "  ", not)
        }
    }
}

/// What follows for a version whose causes are not known.
const NEW_TO_ALL: &str = "so this version counts as new to every repository that uses it";

/// What caused a version, beneath its line: whether it holds a change of
/// its own, each version it took, and why a cause is not named and what
/// follows (each-version-carries-the-path-of-what-caused-it).
fn caused(out: &mut dyn Write, said: &Said) -> io::Result<()> {
    match said.own {
        Some(true) => writeln!(out, "  holds a change of its own")?,
        Some(false) => writeln!(out, "  holds no change of its own")?,
        None => writeln!(out, "  names no cause, {NEW_TO_ALL}")?,
    }
    for taken in &said.takes {
        let (name, repository) = (&taken.takes.name, &taken.takes.repository);
        write!(out, "  took {name} of {repository}")?;
        match &taken.unread {
            None => writeln!(out)?,
            Some(not) => {
                writeln!(out, ", but what caused it is not known, {NEW_TO_ALL}:")?;
                render::not(out, "    ", not)?;
            }
        }
    }
    for merge in &said.unmerged {
        writeln!(
            out,
            "  counts the merge {} as a change of its own, since git could not make it again:",
            merge.revision
        )?;
        render::not(out, "    ", &merge.why)?;
    }
    match &said.unsaid {
        None => {}
        Some(Unsaid::Visibility(not)) => {
            writeln!(
                out,
                "  names no cause, since it is not known whether anyone can read this repository, {NEW_TO_ALL}:"
            )?;
            render::not(out, "    ", not)?;
        }
        Some(unsaid) => writeln!(out, "  names no cause, since {unsaid}, {NEW_TO_ALL}")?,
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
    declarations(out, &publish.declarations)?;
    let declared = matches!(
        &publish.declarations,
        Ok(at) if matches!(at.declares, Declares::Components(_))
    );
    if declared && publish.components.is_empty() {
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
                caused: said,
                ..
            }) => {
                writeln!(
                    out,
                    "{component} {version} ({tag}) from {revision}: index {index}"
                )?;
                caused(out, said)?;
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
                        printable(artifact.build.as_str())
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
    render::left_out(out, "", &publish.unknown_keys)
}

#[cfg(test)]
mod tests {
    use timber_core::carry::{Carried, CarriedChannel, CarriedVersion, Marked};
    use timber_core::{Taken, Unmerged};
    use timber_seams::{
        ChannelId, ChannelName, DeclaredPolicy, Digest, InstallationName, Name, PolicyChannel,
        PolicyInstallation, RepositoryName, Revision, Takes, Version,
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
            waits: vec![],
        }
    }

    /// The declarations of `lib` that `4f2a9c1` is published under: at
    /// `1b2c3d4`, where its landing `named` it as the revision whose gate
    /// judged it, or at itself.
    fn declared_at(named: bool) -> DeclaredAt {
        DeclaredAt {
            revision: Revision::new(if named { "1b2c3d4" } else { "4f2a9c1" }),
            named,
            landed: Revision::new("4f2a9c1"),
            declares: Declares::Components(vec![ComponentName::new("lib")]),
        }
    }

    /// A publish of `4f2a9c1` under `declarations`, `lib` unchanged where
    /// they declare it.
    fn under(declarations: SeamResult<DeclaredAt>) -> Publish {
        let declared = matches!(
            &declarations,
            Ok(at) if matches!(at.declares, Declares::Components(_))
        );
        Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            components: if declared { vec![unchanged()] } else { vec![] },
            declarations,
            unknown_keys: vec![],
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
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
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

    /// A publish whose head was left out of the ledger warns of it after
    /// its answer and before its drive's line as text, and as JSON names
    /// it among the document's `warnings`; one whose writes left none out
    /// names no warning in either (store-heads: The host's machine key
    /// signs each head).
    #[test]
    fn a_heads_warning_is_written_after_the_answer_as_text_and_as_json() {
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
        };
        let warning = "the head of timber_local is not in the ledger: the host's key SHA256:abc stands for no machine of the domain; an owner adds it with timber init --key <owner key>";
        let drive = weir_resident::store::DriveId::new("local").unwrap();
        let shown = |json_wanted: bool, warnings: &[String]| {
            let mut out = Vec::new();
            rendered(
                &mut out,
                json_wanted,
                &Ok(publish.clone()),
                Some(&drive),
                warnings,
            )
            .unwrap();
            String::from_utf8(out).unwrap()
        };
        let warned = [warning.to_string()];
        let text = shown(false, &warned);
        assert!(
            text.ends_with(&format!("warning: {warning}\ndrive local\n")),
            "{text}"
        );
        assert!(text.starts_with(&written(publish.clone())), "{text}");
        let value: serde_json::Value = serde_json::from_str(&shown(true, &warned)).unwrap();
        assert_eq!(value["warnings"], serde_json::json!([warning]));
        assert_eq!(value["drive"], "local");

        assert!(!shown(false, &[]).contains("warning:"));
        let quiet: serde_json::Value = serde_json::from_str(&shown(true, &[])).unwrap();
        assert_eq!(quiet.get("warnings"), None, "{quiet}");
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
            caused: Said {
                own: Some(true),
                ..Said::default()
            },
        };
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![(ComponentName::new("lib"), Ok(published))],
        };
        let lines: Vec<String> = written(publish.clone())
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(
            lines[1..5],
            [
                format!("lib 0.2.0 (lib-v0.2.0) from 4f2a9c1: index {index}"),
                "  holds a change of its own".to_string(),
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

    fn beneath(said: &Said) -> String {
        let mut out = Vec::new();
        caused(&mut out, said).unwrap();
        String::from_utf8(out).unwrap()
    }

    /// `lint`'s `0.2.0` of `acme/tools` taken, and why it was not read.
    fn lint(unread: Option<SeamError>) -> Taken {
        Taken {
            takes: Takes {
                registry: "registry.example.com/acme".into(),
                repository: root("acme", "tools"),
                name: Name::new("lint:lint-v0.2.0"),
                index: Digest::of(b"lint 0.2.0's index"),
                after: Version::new("0.1.0"),
            },
            unread,
        }
    }

    #[test]
    fn the_text_says_what_a_version_took_and_whether_it_holds_a_change_of_its_own() {
        let mut said = Said {
            own: Some(false),
            takes: vec![lint(None)],
            ..Said::default()
        };
        assert_eq!(
            beneath(&said),
            "  holds no change of its own\n  took lint:lint-v0.2.0 of acme/tools\n"
        );
        said.own = Some(true);
        assert!(beneath(&said).starts_with("  holds a change of its own\n"));
        assert_eq!(
            beneath(&Said::default()),
            "  names no cause, so this version counts as new to every repository that uses it\n"
        );
    }

    #[test]
    fn the_text_says_why_a_version_taken_was_not_read_and_what_follows() {
        let store = Source::new(Seam::Store, "registry registry.example.com/acme");
        let not = SeamError::unreadable(&store, "lint", Some("connection refused".into()));
        let said = Said {
            own: Some(true),
            takes: vec![lint(Some(not))],
            ..Said::default()
        };
        assert_eq!(
            beneath(&said),
            "  holds a change of its own\n\
             \x20 took lint:lint-v0.2.0 of acme/tools, but what caused it is not known, \
             so this version counts as new to every repository that uses it:\n\
             \x20   the store (registry registry.example.com/acme) could not read lint\n\
             connection refused\n"
        );

        let origin = Source::history("origin");
        let not = |said: &str| SeamError::unreadable(&origin, "it", Some(said.into()));
        let said = Said {
            own: Some(true),
            unmerged: vec![Unmerged {
                revision: Revision::new("4f2a9c1"),
                why: not("unknown option"),
            }],
            unsaid: Some(Unsaid::Visibility(not("answered 503"))),
            ..Said::default()
        };
        let text = beneath(&said);
        for words in [
            "merge 4f2a9c1",
            "unknown option",
            "names no cause",
            "answered 503",
        ] {
            assert!(text.contains(words), "no {words} in {text}");
        }
        let many = beneath(&Said {
            own: Some(true),
            unsaid: Some(Unsaid::TooMany),
            ..Said::default()
        });
        assert!(many.contains("too many to name"), "{many}");
        assert!(!many.contains("32") && !many.contains("256"), "{many}");
    }

    #[test]
    fn the_text_names_the_policy_before_the_components() {
        let installation = |name: &str| PolicyInstallation {
            component: ComponentName::new("lib"),
            installation: InstallationName::new(name),
            channel: ChannelName::new("beta"),
            applied_by: None,
            machine: None,
            address: None,
            agents: timber_seams::AgentRules::default(),
        };
        let channel = |name: &str| PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new(name),
            promotes_from: None,
            after: vec![],
            policy: None,
            require: vec![],
            approvers: vec![],
            followers_see: vec![],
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
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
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

    // Requirement: An older policy is read without the keys that timber does
    // not know

    /// A publish under an older policy read without `aprovers` names it in
    /// its text and in its JSON; one of a clean policy says nothing of keys.
    #[test]
    fn unknown_key_answer_of_a_publish_names_the_key_or_says_nothing() {
        let publish = |unknown_keys| Publish {
            unknown_keys,
            ..under(Ok(declared_at(false)))
        };
        let named = publish(vec![timber_seams::UnknownKey {
            revision: Revision::new("4f2a9c1"),
            table: Some("[channels.stable]".into()),
            key: "aprovers".into(),
            instead: Some("approvers".into()),
        }]);
        let clean = publish(vec![]);
        assert_eq!(
            written(named.clone()),
            format!(
                "{}left out of the policy at 4f2a9c1: [channels.stable] aprovers, which timber \
                 does not know (approvers is the closest)\n",
                written(clean.clone())
            )
        );
        assert_eq!(exit(&Ok(named.clone())), render::OK);
        assert_eq!(
            answer_json(&Ok(named))["value"]["unknown_keys"],
            serde_json::json!([{
                "revision": "4f2a9c1",
                "table": "[channels.stable]",
                "key": "aprovers",
                "instead": "approvers",
            }])
        );
        let json = answer_json(&Ok(clean));
        assert_eq!(json["value"].get("unknown_keys"), None, "{json}");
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
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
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

    /// A policy the drive store refuses prints the store's reason in text and
    /// in JSON, and exits 1 though each component was published
    /// (absent-refused-and-unreadable-are-three-answers).
    #[test]
    fn a_policy_refused_prints_its_reason_and_exits_1() {
        let refused = SeamError::refused(
            &Source::new(Seam::DriveStore, "drive"),
            timber_seams::Why::Said,
            Some("the store takes no policy now".into()),
        );
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Err(refused),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
        };
        let text = written(publish.clone());
        for named in [
            "the store takes no policy now",
            "\nlib unchanged since lib-v0.1.0\n",
        ] {
            assert!(text.contains(named), "{named} is not in {text}");
        }
        let json = answer_json(&Ok(publish.clone()));
        let policy = &json["value"]["policy"];
        assert_eq!(policy["error"]["kind"], "refused", "{json}");
        assert_eq!(policy["error"]["why"], "said", "{json}");
        assert_eq!(exit(&Ok(publish)), 1);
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
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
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

    #[test]
    fn the_declarations_of_a_judging_revision_are_named_after_the_policy() {
        let publish = under(Ok(declared_at(true)));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        declarations at 1b2c3d4, whose gate judged 4f2a9c1
        lib unchanged since lib-v0.1.0
        ");
        let json = answer_json(&Ok(publish.clone()));
        assert_eq!(
            json["value"]["declarations"],
            serde_json::json!({
                "answer": "ok",
                "value": { "revision": "1b2c3d4", "named": true, "components": ["lib"] },
            }),
            "{json}"
        );
        assert_eq!(exit(&Ok(publish)), 0);
    }

    #[test]
    fn a_judging_revision_that_declares_no_component_is_named_with_its_file_and_exits_0() {
        let publish = under(Ok(DeclaredAt {
            declares: Declares::Lacks(".config/timber.toml".into()),
            ..declared_at(true)
        }));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        1b2c3d4 holds no .config/timber.toml: no component declared
        ");
        let json = answer_json(&Ok(publish.clone()));
        assert_eq!(
            json["value"]["declarations"]["value"],
            serde_json::json!({
                "revision": "1b2c3d4",
                "named": true,
                "lacks": ".config/timber.toml",
            }),
            "{json}"
        );
        assert_eq!(json["value"]["components"], serde_json::json!([]));
        assert_eq!(exit(&Ok(publish)), 0);
    }

    #[test]
    fn a_landing_that_names_no_judging_revision_prints_no_line_of_its_declarations() {
        let publish = under(Ok(declared_at(false)));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        lib unchanged since lib-v0.1.0
        ");
        let json = answer_json(&Ok(publish));
        assert_eq!(
            json["value"]["declarations"]["value"],
            serde_json::json!({ "revision": "4f2a9c1", "named": false, "components": ["lib"] }),
            "{json}"
        );
    }

    #[test]
    fn declarations_that_cannot_be_read_print_their_words_and_exit_unreadable() {
        let unreadable = SeamError::unreadable(
            &Source::new(Seam::Policy, "file"),
            "the declarations at 1b2c3d4",
            Some("bad file".into()),
        );
        let publish = under(Err(unreadable.clone()));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        declarations:
          the policy (file) could not read the declarations at 1b2c3d4
        bad file
        ");
        assert_eq!(exit(&Ok(publish)), render::code(&unreadable));
    }

    #[test]
    fn declarations_refused_print_both_components_and_exit_refused() {
        let refused = SeamError::refused(
            &Source::new(Seam::Policy, "file"),
            timber_seams::Why::DeclaredTwice {
                first: ComponentName::new("lib"),
                second: ComponentName::new("web"),
                what: "prefix `v`".into(),
            },
            None,
        );
        let publish = under(Err(refused.clone()));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        declarations:
          the policy (file) refused: the components lib and web declare one prefix `v`
        ");
        assert_eq!(exit(&Ok(publish)), render::code(&refused));
    }
}
