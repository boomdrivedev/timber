//! The versions of a drive's repositories, as another tool on the host is
//! answered them: for each repository, each channel's newest version and
//! when the channel moved there, and each version with its notes, the
//! moves that brought a channel to it, and the installations that run it
//! (timber-answers-for-a-followed-repository-as-for-the-drives-own).
//!
//! An entry is made of what it is handed and of nothing else: the
//! repository's chains as [`crate::channel`] answers them, and its
//! versions as [`crate::published`] or [`unrendered`] gives them. It reads
//! no socket, no clock and no file, and renders no notes. Each head, each
//! version's notes and what runs each version is its own answer, so one
//! that is not answered takes nothing else from the entry
//! (absent-refused-and-unreadable-are-three-answers).

use serde::{Serialize, Serializer};
use timber_seams::{
    Branch, ChannelId, ChannelName, ComponentName, Digest, DriveStore, Publish, Read,
    RepositoryName, Seam, SeamError, SeamResult, Seams, Source, Version,
};

use crate::check::by_version;
use crate::status::{never_absent, versions_held};
use crate::{answer_json, Channel, History, Landed, RunsOn, Shown, Status, StatusAsk, BOUND};

/// What a drive's timber store says of its repositories' versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DriveVersions {
    pub drive: String,
    pub repositories: Vec<RepositoryVersions>,
}

/// One repository of the drive: how the drive's store was read for it, each
/// channel that has moved, and each version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RepositoryVersions {
    pub repository: RepositoryName,
    pub read: Read,
    pub channels: Vec<ChannelHead>,
    pub versions: Vec<VersionHeld>,
}

/// A channel and the version it is at, its own answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelHead {
    pub component: ComponentName,
    pub channel: ChannelName,
    #[serde(serialize_with = "one_answer")]
    pub head: SeamResult<HeadMoved>,
}

/// The version a channel is at, and the moment of the move that brought it
/// there, in seconds since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeadMoved {
    pub version: Version,
    pub index: Digest,
    pub moved_at: u64,
}

/// A version, known by its component, its version and its index: its tag
/// where the store holds its publish, each move that brought a channel to
/// it, oldest first, its notes, and each installation that runs it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VersionHeld {
    pub component: ComponentName,
    pub version: Version,
    pub index: Digest,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    pub moves: Vec<MoveTo>,
    #[serde(serialize_with = "one_answer")]
    pub notes: SeamResult<String>,
    #[serde(serialize_with = "one_answer")]
    pub runs: SeamResult<Vec<RunsOn>>,
}

/// One move of a channel to a version, at its moment, in seconds since the
/// Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MoveTo {
    pub channel: ChannelName,
    pub moved_at: u64,
}

/// An inner answer in the one form every surface renders.
fn one_answer<T: Serialize, S: Serializer>(
    answer: &SeamResult<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

fn source() -> Source {
    Source::new(Seam::DriveStore, BOUND)
}

/// `repository`'s entry, the drive's store read for it as `read` says: each
/// of `channels` that has moved, in the order given, at the last move of its
/// chain (a-channels-head-is-read-from-its-chain), and each version of
/// `published`, with each version that an answered chain moved a channel to
/// and no publish names, by component, then by the version rules.
pub fn entry(
    repository: &RepositoryName,
    read: Read,
    channels: &[(ChannelId, SeamResult<Channel>)],
    published: Option<Status>,
) -> RepositoryVersions {
    let mut versions: Vec<VersionHeld> = published
        .into_iter()
        .flat_map(|status| status.components)
        .flat_map(|component| component.versions)
        .map(held)
        .collect();
    let mut heads = Vec::new();
    for (id, at) in channels {
        let component = id.component_name();
        let head = match at {
            Ok(Channel::Empty { .. }) => continue,
            Err(not) => Err(not.clone()),
            Ok(Channel::At { head, chain, .. }) => {
                for (_, promotion) in chain {
                    let to = &promotion.to;
                    let of = versions.iter().position(|v| {
                        v.component == component && v.version == to.version && v.index == to.index
                    });
                    let of = of.unwrap_or_else(|| {
                        versions.push(unpublished(&component, &to.version, &to.index));
                        versions.len() - 1
                    });
                    versions[of].moves.push(MoveTo {
                        channel: id.name.clone(),
                        moved_at: promotion.at,
                    });
                }
                Ok(HeadMoved {
                    version: head.to.version.clone(),
                    index: head.to.index.clone(),
                    moved_at: head.at,
                })
            }
        };
        heads.push(ChannelHead {
            component,
            channel: id.name.clone(),
            head,
        });
    }
    for version in &mut versions {
        version.moves.sort_by_key(|moved| moved.moved_at);
    }
    versions.sort_by(|a, b| {
        a.component
            .cmp(&b.component)
            .then_with(|| by_version(&a.version, &b.version))
            .then_with(|| a.index.cmp(&b.index))
    });
    RepositoryVersions {
        repository: repository.clone(),
        read,
        channels: heads,
        versions,
    }
}

/// A version the store holds the publish of, with no move yet. Its notes
/// are the text, also where that names no step; absent where its publish
/// has none; and unreadable where they could not be had, whatever answered
/// so, so a reader never takes notes that failed for a version that has
/// none.
fn held(shown: Shown) -> VersionHeld {
    let Shown { entry, notes, runs } = shown;
    let what = notes_of(&entry.component, &entry.version);
    let notes = match notes {
        None => Err(SeamError::absent(&source(), what)),
        Some(Err(not @ (SeamError::Absent(_) | SeamError::Refused(_)))) => Err(
            SeamError::unreadable(not.source(), what, Some(not.to_string())),
        ),
        Some(answered) => answered,
    };
    let runs = runs.unwrap_or_else(|| {
        Err(SeamError::unreadable(
            &source(),
            runs_of(&entry.component, &entry.version),
            None,
        ))
    });
    VersionHeld {
        component: entry.component,
        version: entry.version,
        index: entry.index,
        tag: Some(entry.tag),
        moves: Vec::new(),
        notes,
        runs,
    }
}

/// A version that a chain moved a channel to and whose publish the store
/// does not hold, with no move yet.
fn unpublished(component: &ComponentName, version: &Version, index: &Digest) -> VersionHeld {
    let said = format!("the store holds no publish of {component} {version}");
    VersionHeld {
        component: component.clone(),
        version: version.clone(),
        index: index.clone(),
        tag: None,
        moves: Vec::new(),
        notes: Err(SeamError::unreadable(
            &source(),
            notes_of(component, version),
            Some(said.clone()),
        )),
        runs: Err(SeamError::unreadable(
            &source(),
            runs_of(component, version),
            Some(said),
        )),
    }
}

fn notes_of(component: &ComponentName, version: &Version) -> String {
    format!("the notes of {component} {version}")
}

fn runs_of(component: &ComponentName, version: &Version) -> String {
    format!("what runs {component} {version}")
}

/// The versions the store holds where nothing can render their notes or
/// read what runs them, for `not`: each with `not` as its notes, where its
/// publish names notes, and as what runs it, never absent, since both are
/// only out of reach. The store's own answer where it holds none or cannot
/// be read.
pub fn unrendered(drive_store: &dyn DriveStore, not: &SeamError) -> SeamResult<Status> {
    let unread = |what: String| never_absent(&what, not.clone());
    let mut status = versions_held(drive_store, &StatusAsk::default(), |entry: &Publish, _| {
        Err(unread(notes_of(&entry.component, &entry.version)))
    })?;
    for shown in status
        .components
        .iter_mut()
        .flat_map(|component| &mut component.versions)
    {
        let what = runs_of(&shown.entry.component, &shown.entry.version);
        shown.runs = Some(Err(unread(what)));
    }
    Ok(status)
}

/// The drive store handed the roots that the record of claimed versions
/// names at `branch`'s landed head, so a repository that moved is read
/// across its names. Where the head, the landing or the record cannot be
/// read, the drive store reads across the one name it has.
pub fn hand_roots(seams: &Seams, history: &History, branch: &Branch) {
    let _ = history
        .head(branch)
        .and_then(|head| Landed::check(seams.landing.as_ref(), branch, &head))
        .and_then(|landed| crate::carry::hand_roots(seams, history, &landed));
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{InstallationName, Moved, Promotion, Revision, Satisfied, SignerId, Why};

    use super::*;
    use crate::Versions;

    fn lib() -> ComponentName {
        ComponentName::new("lib")
    }

    fn app() -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }
    }

    fn index(version: &str) -> Digest {
        Digest::of(version.as_bytes())
    }

    fn channel(name: &str) -> ChannelId {
        ChannelId::new(Some(lib()), ChannelName::new(name))
    }

    fn shown(version: &str, notes: Option<SeamResult<String>>) -> Shown {
        Shown {
            entry: Publish {
                component: lib(),
                version: Version::new(version),
                tag: format!("lib-v{version}"),
                revision: Revision::new("4f2a9c1"),
                branch: Branch::new("main"),
                index: index(version),
                store: Source::new(Seam::Store, "fake"),
                notes: None,
                link: None,
            },
            notes,
            runs: Some(Ok(vec![])),
        }
    }

    fn noted(version: &str) -> Shown {
        shown(version, Some(Ok(format!("what {version} brings\n"))))
    }

    fn published(versions: Vec<Shown>) -> Option<Status> {
        Some(Status {
            components: vec![Versions {
                component: lib(),
                versions,
            }],
        })
    }

    /// The chain of `name`, moved to each version at its moment.
    fn chain(name: &str, moves: &[(&str, u64)]) -> (ChannelId, SeamResult<Channel>) {
        let chain: Vec<(Digest, Promotion)> = moves
            .iter()
            .map(|(version, at)| {
                let promotion = Promotion {
                    channel: ChannelName::new(name),
                    component: lib(),
                    to: Moved {
                        version: Version::new(*version),
                        index: index(version),
                    },
                    from: None,
                    predecessor: None,
                    asked_by: Some(SignerId::new("gate")),
                    asker: None,
                    cause: None,
                    policy: Satisfied {
                        revision: Revision::new("4f2a9c1"),
                        claims: vec![],
                    },
                    at: *at,
                };
                (Digest::of(format!("{name} at {at}").as_bytes()), promotion)
            })
            .collect();
        let at = Channel::At {
            head: chain.last().expect("a chain has a move").1.clone(),
            chain,
            read: Read::Source,
        };
        (channel(name), Ok(at))
    }

    fn forked(name: &str) -> (ChannelId, SeamResult<Channel>) {
        let claims = vec![Digest::of(b"one"), Digest::of(b"other")];
        let why = Why::Fork {
            predecessor: None,
            claims,
        };
        let fork = SeamError::refused(&source(), why, None);
        (channel(name), Err(fork))
    }

    fn made(
        channels: &[(ChannelId, SeamResult<Channel>)],
        published: Option<Status>,
    ) -> RepositoryVersions {
        entry(&app(), Read::Source, channels, published)
    }

    fn head_of<'e>(entry: &'e RepositoryVersions, name: &str) -> &'e SeamResult<HeadMoved> {
        let of = entry.channels.iter().find(|c| c.channel.as_str() == name);
        &of.unwrap_or_else(|| panic!("no {name} in {entry:?}")).head
    }

    fn version_of<'e>(entry: &'e RepositoryVersions, version: &str) -> &'e VersionHeld {
        let of = entry
            .versions
            .iter()
            .find(|v| v.version.as_str() == version);
        of.unwrap_or_else(|| panic!("no {version} in {entry:?}"))
    }

    fn at(version: &str, moved_at: u64) -> SeamResult<HeadMoved> {
        Ok(HeadMoved {
            version: Version::new(version),
            index: index(version),
            moved_at,
        })
    }

    fn move_of(name: &str, moved_at: u64) -> MoveTo {
        MoveTo {
            channel: ChannelName::new(name),
            moved_at,
        }
    }

    #[test]
    fn the_versions_answer_is_the_shape_the_question_promises() {
        let runs = RunsOn {
            installation: InstallationName::new("site"),
            converged_at: "2026-12-05T14:02:11Z".into(),
            at: 1_767_225_700,
        };
        let held = |version: &str| VersionHeld {
            component: lib(),
            version: Version::new(version),
            index: index(version),
            tag: Some(format!("lib-v{version}")),
            moves: vec![],
            notes: Ok("what it brings\n".into()),
            runs: Ok(vec![]),
        };
        let answer = DriveVersions {
            drive: "d1".into(),
            repositories: vec![RepositoryVersions {
                repository: app(),
                read: Read::Kept {
                    at: 1_767_225_800,
                    said: "connection refused".into(),
                },
                channels: vec![
                    ChannelHead {
                        component: lib(),
                        channel: ChannelName::new("next"),
                        head: at("0.2.0", 1_767_225_602),
                    },
                    ChannelHead {
                        component: lib(),
                        channel: ChannelName::new("slow"),
                        head: Err(SeamError::refused(
                            &source(),
                            Why::Said,
                            Some("the chain cannot be told".into()),
                        )),
                    },
                ],
                versions: vec![
                    unpublished(&lib(), &Version::new("0.0.1"), &index("0.0.1")),
                    VersionHeld {
                        notes: Err(SeamError::absent(&source(), "the notes of lib 0.1.0")),
                        ..held("0.1.0")
                    },
                    VersionHeld {
                        moves: vec![move_of("next", 1_767_225_602)],
                        runs: Ok(vec![runs]),
                        ..held("0.2.0")
                    },
                ],
            }],
        };
        let source = json!({ "seam": "drive_store", "profile": BOUND });
        assert_eq!(
            answer_json(&Ok::<_, SeamError>(answer)),
            json!({ "answer": "ok", "value": {
                "drive": "d1",
                "repositories": [{
                    "repository": { "owner": "acme", "name": "app" },
                    "read": { "kept": { "at": 1_767_225_800, "said": "connection refused" } },
                    "channels": [
                        { "component": "lib", "channel": "next", "head": {
                            "answer": "ok",
                            "value": {
                                "version": "0.2.0",
                                "index": index("0.2.0").to_string(),
                                "moved_at": 1_767_225_602,
                            },
                        } },
                        { "component": "lib", "channel": "slow", "head": {
                            "answer": "refused",
                            "refused": {
                                "source": source,
                                "why": "said",
                                "said": "the chain cannot be told",
                            },
                        } },
                    ],
                    "versions": [
                        {
                            "component": "lib",
                            "version": "0.0.1",
                            "index": index("0.0.1").to_string(),
                            "moves": [],
                            "notes": { "answer": "unreadable", "unreadable": {
                                "source": source,
                                "what": "the notes of lib 0.0.1",
                                "said": "the store holds no publish of lib 0.0.1",
                            } },
                            "runs": { "answer": "unreadable", "unreadable": {
                                "source": source,
                                "what": "what runs lib 0.0.1",
                                "said": "the store holds no publish of lib 0.0.1",
                            } },
                        },
                        {
                            "component": "lib",
                            "version": "0.1.0",
                            "index": index("0.1.0").to_string(),
                            "tag": "lib-v0.1.0",
                            "moves": [],
                            "notes": { "answer": "absent", "absent": {
                                "source": source,
                                "what": "the notes of lib 0.1.0",
                            } },
                            "runs": { "answer": "ok", "value": [] },
                        },
                        {
                            "component": "lib",
                            "version": "0.2.0",
                            "index": index("0.2.0").to_string(),
                            "tag": "lib-v0.2.0",
                            "moves": [{ "channel": "next", "moved_at": 1_767_225_602 }],
                            "notes": { "answer": "ok", "value": "what it brings\n" },
                            "runs": { "answer": "ok", "value": [{
                                "installation": "site",
                                "converged_at": "2026-12-05T14:02:11Z",
                                "at": 1_767_225_700,
                            }] },
                        },
                    ],
                }],
            } })
        );
    }

    #[test]
    fn entry_of_a_channel_moved_twice_is_at_its_last_move() {
        let entry = made(
            &[chain("next", &[("0.1.0", 10), ("0.2.0", 20)])],
            published(vec![noted("0.2.0"), noted("0.1.0")]),
        );
        assert_eq!(*head_of(&entry, "next"), at("0.2.0", 20));
        let order: Vec<&str> = entry.versions.iter().map(|v| v.version.as_str()).collect();
        assert_eq!(order, ["0.1.0", "0.2.0"]);
        assert_eq!(version_of(&entry, "0.1.0").moves, [move_of("next", 10)]);
        assert_eq!(version_of(&entry, "0.2.0").moves, [move_of("next", 20)]);
    }

    #[test]
    fn entry_of_a_channel_moved_back_gives_the_older_version_both_its_moves() {
        let entry = made(
            &[
                chain("next", &[("0.1.0", 10), ("0.2.0", 20), ("0.1.0", 40)]),
                chain("slow", &[("0.1.0", 30)]),
            ],
            published(vec![noted("0.1.0"), noted("0.2.0")]),
        );
        assert_eq!(*head_of(&entry, "next"), at("0.1.0", 40));
        assert_eq!(
            version_of(&entry, "0.1.0").moves,
            [
                move_of("next", 10),
                move_of("slow", 30),
                move_of("next", 40)
            ]
        );
    }

    #[test]
    fn entry_with_no_move_has_no_channel_and_its_versions() {
        let empty = Channel::Empty { read: Read::Source };
        let entry = made(
            &[(channel("next"), Ok(empty))],
            published(vec![noted("0.1.0")]),
        );
        assert_eq!(entry.channels, []);
        assert_eq!(entry.versions.len(), 1);
    }

    #[test]
    fn entry_with_a_fork_answers_the_channel_beside_it() {
        let entry = made(
            &[forked("next"), chain("slow", &[("0.1.0", 10)])],
            published(vec![noted("0.1.0")]),
        );
        let Err(SeamError::Refused(refused)) = head_of(&entry, "next") else {
            panic!("a fork answered {entry:?}")
        };
        assert_eq!(
            refused.why,
            Why::Fork {
                predecessor: None,
                claims: vec![Digest::of(b"one"), Digest::of(b"other")]
            }
        );
        assert_eq!(*head_of(&entry, "slow"), at("0.1.0", 10));
        assert_eq!(version_of(&entry, "0.1.0").moves, [move_of("slow", 10)]);
    }

    #[test]
    fn entry_of_a_version_no_channel_took_has_no_moves() {
        let entry = made(
            &[chain("next", &[("0.1.0", 10)])],
            published(vec![noted("0.1.0"), noted("0.3.0")]),
        );
        assert_eq!(version_of(&entry, "0.3.0").moves, []);
    }

    #[test]
    fn entry_of_a_version_with_no_publish_recorded_says_so_beside_its_move() {
        let entry = made(&[chain("next", &[("0.1.0", 10)])], None);
        let held = version_of(&entry, "0.1.0");
        assert_eq!(held.tag, None);
        assert_eq!(held.moves, [move_of("next", 10)]);
        for not in [held.notes.clone().err(), held.runs.clone().err()] {
            let Some(SeamError::Unreadable(u)) = not else {
                panic!("a version with no publish answered {held:?}")
            };
            assert_eq!(
                u.said.as_deref(),
                Some("the store holds no publish of lib 0.1.0")
            );
        }
    }

    #[test]
    fn entry_gives_notes_as_text_absent_or_unreadable_and_nothing_else() {
        let gone = SeamError::absent(&Source::history("local"), "template at 4f2a9c1");
        let refused = SeamError::refused(&source(), Why::Said, Some("no".into()));
        let entry = made(
            &[chain("next", &[("0.5.0", 10)])],
            published(vec![
                shown("0.1.0", None),
                shown("0.2.0", Some(Ok("\n".into()))),
                shown("0.3.0", Some(Err(gone))),
                shown("0.4.0", Some(Err(refused))),
                noted("0.5.0"),
            ]),
        );
        let Err(SeamError::Absent(none)) = &version_of(&entry, "0.1.0").notes else {
            panic!("a version with no notes answered {entry:?}")
        };
        assert_eq!(none.what, "the notes of lib 0.1.0");
        assert_eq!(version_of(&entry, "0.2.0").notes, Ok("\n".into()));
        for (version, words) in [("0.3.0", "template at 4f2a9c1"), ("0.4.0", "refused")] {
            let Err(SeamError::Unreadable(u)) = &version_of(&entry, version).notes else {
                panic!("notes that failed answered {entry:?}")
            };
            assert_eq!(u.what, format!("the notes of lib {version}"));
            assert!(
                u.said.as_deref().unwrap_or_default().contains(words),
                "{u:?}"
            );
        }
        assert_eq!(*head_of(&entry, "next"), at("0.5.0", 10));
    }
}
