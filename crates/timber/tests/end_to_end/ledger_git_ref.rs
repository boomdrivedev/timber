//! Spec git-ref-ledger: the ledger seam held as git refs, each test over
//! a bare remote and clones of it in a scratch directory, and the suite's
//! ledger group over it. Needs git alone, so it is in the fast layer.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::scratch::{git, git_fails, Repo, Scratch};
use timber::profiles::ledger::git_ref::GitRef;
use timber_conformance::seams::ledger::{self, LedgerRig};
use timber_conformance::{run, Rig};
use timber_fakes::FakeSigner;
use timber_seams::{
    Chain, ChannelId, ChannelName, ComponentName, Digest, Envelope, Ledger, Moved, Promotion, Read,
    Revision, Satisfied, SeamError, Signer, SignerId, Version, Why,
};

const GATE: &str = "gate";

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

fn ledger_ref(channel: &ChannelId) -> String {
    format!("refs/timber/ledger/{}", channel.spelled())
}

/// The `n`th promotion of `channel`, signed as the gate, at a time of its
/// own.
fn promotion(channel: &ChannelId, n: u32) -> Envelope {
    let body = Promotion {
        channel: channel.name.clone(),
        component: channel.component_name(),
        to: Moved {
            version: Version::new(format!("0.{n}.0")),
            index: Digest::of(format!("{channel}'s index {n}").as_bytes()),
        },
        from: None,
        predecessor: None,
        asked_by: SignerId::new(GATE),
        policy: Satisfied {
            revision: Revision::new(format!("{n:040x}")),
            claims: vec![],
        },
        at: 1_767_225_600 + u64::from(n),
    };
    let signer = FakeSigner::new();
    signer.hold(&SignerId::new(GATE));
    signer
        .sign(
            &body.claim(Revision::new(format!("{n:040x}"))),
            &SignerId::new(GATE),
        )
        .unwrap()
}

/// A bare remote, the repository the ledger reads, and the ledger bound
/// to it with `origin`.
struct GitRefRig {
    scratch: Scratch,
    ledger: GitRef,
}

impl GitRefRig {
    fn new() -> GitRefRig {
        let scratch = Scratch::new();
        let ledger = GitRef::new(&scratch.repo.path, Some("origin".into()));
        GitRefRig { scratch, ledger }
    }
}

impl Rig for GitRefRig {
    fn profile(&self) -> String {
        "git_ref".into()
    }
}

impl LedgerRig for GitRefRig {
    fn ledger(&self) -> &dyn Ledger {
        &self.ledger
    }

    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope {
        promotion(channel, n)
    }

    /// Two promotions appended and read, then the remote's ref forced to
    /// a sibling of the second, naming the first, from another clone.
    fn fork(&self, channel: &ChannelId) -> [Envelope; 2] {
        let (first, ours, theirs) = (
            promotion(channel, 1),
            promotion(channel, 2),
            promotion(channel, 3),
        );
        self.ledger.append(channel, &first, None).unwrap();
        self.ledger
            .append(channel, &ours, Some(&first.digest()))
            .unwrap();
        self.ledger.chain(channel).unwrap();
        let name = ledger_ref(channel);
        let other = self.scratch.clone_as("forker");
        let root = self.scratch.repo.git(&["rev-parse", &format!("{name}~1")]);
        other.git(&["fetch", "-q", "origin", &format!("{name}:{name}")]);
        other.git(&["update-ref", &name, &root]);
        GitRef::new(&other.path, None)
            .append(channel, &theirs, Some(&first.digest()))
            .unwrap();
        other.git(&["push", "-q", "--force", "origin", &name]);
        [ours, theirs]
    }

    /// The remote removed, and git's words for listing it.
    fn unreachable(&self) -> String {
        fs::remove_dir_all(&self.scratch.remote).unwrap();
        git_fails(
            &self.scratch.repo.path,
            &["ls-remote", "origin", &ledger_ref(&stable())],
        )
    }
}

#[test]
fn the_ledgers_group_over_a_git_ref_with_a_remote() {
    let report = run(ledger::GROUP, &ledger::scenarios(), &|| {
        Box::new(GitRefRig::new())
    });
    assert_eq!(report.profile, "git_ref");
    assert!(report.not_applicable.is_empty(), "{report:?}");
    report.assert();
}

// Requirement: One ref per channel, one claim per commit

#[test]
fn a_chain_read_from_the_ref_is_a_commit_per_claim_each_on_the_one_before() {
    let rig = GitRefRig::new();
    let (first, second) = (promotion(&stable(), 1), promotion(&stable(), 2));
    rig.ledger.append(&stable(), &first, None).unwrap();
    rig.ledger
        .append(&stable(), &second, Some(&first.digest()))
        .unwrap();
    for at in [&rig.scratch.repo.path, &rig.scratch.remote] {
        let head = git(at, &["rev-parse", &ledger_ref(&stable())]);
        let parents = git(at, &["rev-list", "--parents", "-n", "1", &head]);
        let [_, parent] = parents.split(' ').collect::<Vec<_>>()[..] else {
            panic!("the head has other than one parent: {parents}")
        };
        let held = |commit: &str| -> Envelope {
            serde_json::from_str(&git(
                at,
                &["cat-file", "blob", &format!("{commit}:promotion.json")],
            ))
            .unwrap()
        };
        assert_eq!(held(&head), second);
        assert_eq!(held(parent), first);
        let roots = git(at, &["rev-list", "--max-parents=0", &head]);
        assert_eq!(roots, parent, "the first claim's commit has a parent");
        let message = git(at, &["log", "-1", "--format=%an <%ae> %at %s", &head]);
        assert_eq!(
            message,
            format!(
                "timber <timber@localhost> 1767225602 promotion {}",
                second.digest()
            )
        );
    }
    assert_eq!(
        rig.ledger.chain(&stable()),
        Ok(Chain {
            claims: vec![first, second],
            read: Read::Source,
        })
    );
    let status = rig.scratch.repo.git(&["status", "--porcelain"]);
    assert_eq!(status, "", "the working tree or index was touched");
}

#[test]
fn a_components_chain_is_held_at_its_ref_alone() {
    let rig = GitRefRig::new();
    let lib = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"));
    let first = promotion(&lib, 1);
    rig.ledger.append(&lib, &first, None).unwrap();
    for at in [&rig.scratch.repo.path, &rig.scratch.remote] {
        let refs = git(
            at,
            &["for-each-ref", "--format=%(refname)", "refs/timber/ledger/"],
        );
        assert_eq!(refs, "refs/timber/ledger/lib/beta");
    }
    assert_eq!(rig.ledger.chain(&lib).map(|c| c.claims), Ok(vec![first]));
    for other in [
        ChannelId::new(None, ChannelName::new("beta")),
        ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("beta")),
    ] {
        assert!(
            matches!(rig.ledger.chain(&other), Err(SeamError::Absent(_))),
            "{other} holds lib's claim"
        );
    }
}

/// A repository whose `stable` ref names `commit`, read with no remote.
fn bound_at(repo: &Repo, commit: &str) -> GitRef {
    repo.git(&["update-ref", &ledger_ref(&stable()), commit]);
    GitRef::new(&repo.path, None)
}

fn unreadable_naming(answer: timber_seams::SeamResult<Chain>, commit: &str) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains(commit), "{u:?} names no {commit}")
        }
        other => panic!("a ref holding no chain answered {other:?}"),
    }
}

#[test]
fn a_ref_naming_a_commit_with_two_parents_or_holding_no_claim_is_unreadable_naming_it() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let ledger = GitRef::new(&repo.path, None);
    ledger
        .append(&stable(), &promotion(&stable(), 1), None)
        .unwrap();
    let one = repo.git(&["rev-parse", &ledger_ref(&stable())]);
    let other = GitRef::new(&repo.path, None);
    repo.git(&["update-ref", "-d", &ledger_ref(&stable())]);
    other
        .append(&stable(), &promotion(&stable(), 2), None)
        .unwrap();
    let two = repo.git(&["rev-parse", &ledger_ref(&stable())]);
    let tree = repo.git(&["rev-parse", &format!("{one}^{{tree}}")]);
    let merge = repo.git(&[
        "commit-tree",
        &tree,
        "-p",
        &one,
        "-p",
        &two,
        "-m",
        "two parents",
    ]);
    unreadable_naming(bound_at(repo, &merge).chain(&stable()), &merge);

    let empty = repo.git(&["hash-object", "-w", "-t", "tree", "/dev/null"]);
    let bare = repo.git(&["commit-tree", &empty, "-p", &one, "-m", "no claim"]);
    unreadable_naming(bound_at(repo, &bare).chain(&stable()), &bare);

    repo.write("promotion.json", "not an envelope");
    let blob = repo.git(&["hash-object", "-w", "promotion.json"]);
    let made = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!(
            "printf '100644 blob {blob}\\tpromotion.json\\n' | git -C '{}' mktree",
            repo.path.display()
        ))
        .output()
        .unwrap();
    let tree = String::from_utf8(made.stdout).unwrap().trim().to_string();
    let garbled = repo.git(&["commit-tree", &tree, "-p", &one, "-m", "garbled"]);
    unreadable_naming(bound_at(repo, &garbled).chain(&stable()), &garbled);
}

// Requirement: Append is a push that fast-forwards

#[test]
fn two_hosts_appending_after_one_head_hold_the_first_and_refuse_the_second() {
    let scratch = Scratch::new();
    let a = GitRef::new(&scratch.repo.path, Some("origin".into()));
    let other = scratch.clone_as("other");
    let b = GitRef::new(&other.path, Some("origin".into()));
    let root = promotion(&stable(), 1);
    a.append(&stable(), &root, None).unwrap();
    assert_eq!(a.chain(&stable()).unwrap().claims, vec![root.clone()]);
    assert_eq!(b.chain(&stable()).unwrap().claims, vec![root.clone()]);

    let (first, second) = (promotion(&stable(), 2), promotion(&stable(), 3));
    a.append(&stable(), &first, Some(&root.digest())).unwrap();
    match b.append(&stable(), &second, Some(&root.digest())) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotHead {
                head: Some(first.digest())
            }
        ),
        other => panic!("the second append answered {other:?}"),
    }
    let remote = GitRef::new(&scratch.remote, None);
    assert_eq!(remote.chain(&stable()).unwrap().claims, [root, first]);
}

#[test]
fn a_remote_refusing_for_its_own_reasons_is_refused_with_gits_words_verbatim() {
    let scratch = Scratch::new();
    let ledger = GitRef::new(&scratch.repo.path, Some("origin".into()));
    let root = promotion(&stable(), 1);
    ledger.append(&stable(), &root, None).unwrap();
    let hook = scratch.remote.join("hooks/pre-receive");
    fs::write(
        &hook,
        "#!/bin/sh\necho 'the ledger of stable is frozen by its owner' >&2\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    match ledger.append(&stable(), &promotion(&stable(), 2), Some(&root.digest())) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.why, Why::Said);
            let said = r.said.expect("git's words");
            assert!(
                said.contains("remote: the ledger of stable is frozen by its owner"),
                "{said}"
            );
            assert!(said.contains("pre-receive hook declined"), "{said}");
        }
        other => panic!("a remote's refusal answered {other:?}"),
    }
    assert_eq!(ledger.chain(&stable()).unwrap().claims, [root]);
}

#[test]
fn with_no_remote_the_repositorys_own_ref_moves_only_from_where_it_was_read() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let ledger = GitRef::new(&repo.path, None);
    let root = promotion(&stable(), 1);
    ledger.append(&stable(), &root, None).unwrap();
    let elsewhere = GitRef::new(&repo.path, None);
    let theirs = promotion(&stable(), 2);
    elsewhere
        .append(&stable(), &theirs, Some(&root.digest()))
        .unwrap();
    let at = repo.git(&["rev-parse", &ledger_ref(&stable())]);
    match ledger.append(&stable(), &promotion(&stable(), 3), Some(&root.digest())) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotHead {
                head: Some(theirs.digest())
            }
        ),
        other => panic!("an append after a moved ref answered {other:?}"),
    }
    assert_eq!(repo.git(&["rev-parse", &ledger_ref(&stable())]), at);
    assert_eq!(
        repo.git(&["ls-remote", "origin", &ledger_ref(&stable())]),
        "",
        "a ledger with no remote pushed"
    );
}

// Requirement: A remote that no longer extends what was read is a fork

#[test]
fn a_remote_rewritten_under_a_reader_is_a_fork_and_the_readers_copy_keeps_what_it_read() {
    let rig = GitRefRig::new();
    let [ours, theirs] = rig.fork(&stable());
    let read = rig.scratch.repo.git(&["rev-parse", &ledger_ref(&stable())]);
    match rig.ledger.chain(&stable()) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::Fork {
                predecessor: Some(promotion(&stable(), 1).digest()),
                claims: vec![ours.digest(), theirs.digest()],
            }
        ),
        other => panic!("a forked remote answered {other:?}"),
    }
    assert_eq!(
        rig.scratch.repo.git(&["rev-parse", &ledger_ref(&stable())]),
        read
    );
}

#[test]
fn a_remote_rolled_back_to_an_ancestor_is_unreadable_naming_the_claims_it_lost() {
    let rig = GitRefRig::new();
    let (first, second, third) = (
        promotion(&stable(), 1),
        promotion(&stable(), 2),
        promotion(&stable(), 3),
    );
    rig.ledger.append(&stable(), &first, None).unwrap();
    rig.ledger
        .append(&stable(), &second, Some(&first.digest()))
        .unwrap();
    rig.ledger
        .append(&stable(), &third, Some(&second.digest()))
        .unwrap();
    let name = ledger_ref(&stable());
    let root = git(&rig.scratch.remote, &["rev-parse", &format!("{name}~2")]);
    git(&rig.scratch.remote, &["update-ref", &name, &root]);
    for answer in [
        rig.ledger.chain(&stable()).map(|_| ()),
        rig.ledger
            .append(&stable(), &promotion(&stable(), 4), Some(&third.digest()))
            .map(|_| ()),
    ] {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                for lost in [&second, &third] {
                    assert!(u.what.contains(lost.digest().as_str()), "{u:?}");
                }
                assert!(!u.what.contains(first.digest().as_str()), "{u:?}");
            }
            other => panic!("a remote rolled back answered {other:?}"),
        }
    }
    git(&rig.scratch.remote, &["update-ref", "-d", &name]);
    assert!(matches!(
        rig.ledger.chain(&stable()),
        Err(SeamError::Unreadable(u)) if u.what.contains(first.digest().as_str())
    ));
}

// Requirement: A remote that does not answer is read as last fetched

#[test]
fn the_remote_gone_after_a_read_answers_the_chain_as_last_fetched_with_gits_words() {
    let rig = GitRefRig::new();
    let first = promotion(&stable(), 1);
    rig.ledger.append(&stable(), &first, None).unwrap();
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    rig.ledger.chain(&stable()).unwrap();
    let words = rig.unreachable();
    assert!(
        words.contains("does not appear to be a git repository"),
        "{words}"
    );
    match rig.ledger.chain(&stable()) {
        Ok(Chain {
            claims,
            read: Read::Kept { at, said },
        }) => {
            assert_eq!(claims, vec![first.clone()]);
            assert!(at >= before, "kept at {at}, read at {before}");
            assert_eq!(said, words);
        }
        other => panic!("the remote gone answered {other:?}"),
    }
    match rig
        .ledger
        .append(&stable(), &promotion(&stable(), 2), Some(&first.digest()))
    {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some(words.as_str())),
        other => panic!("an append with the remote gone answered {other:?}"),
    }
    assert_eq!(
        rig.scratch
            .repo
            .git(&["rev-list", "--count", &ledger_ref(&stable())]),
        "1",
        "the copy alone was appended to"
    );
    let never = ChannelId::new(None, ChannelName::new("beta"));
    match rig.ledger.chain(&never) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some(words.as_str())),
        other => panic!("a chain never fetched answered {other:?}"),
    }
}

#[test]
fn an_empty_channel_read_then_the_remote_gone_answers_no_claims_as_last_fetched() {
    let rig = GitRefRig::new();
    let beta = ChannelId::new(None, ChannelName::new("beta"));
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert!(matches!(rig.ledger.chain(&beta), Err(SeamError::Absent(_))));
    let words = rig.unreachable();
    match rig.ledger.chain(&beta) {
        Ok(Chain {
            claims,
            read: Read::Kept { at, said },
        }) => {
            assert_eq!(claims, []);
            assert!(at >= before, "kept at {at}, read at {before}");
            assert_eq!(said, words);
        }
        other => panic!("an empty channel with the remote gone answered {other:?}"),
    }
    match rig.ledger.append(&beta, &promotion(&beta, 1), None) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some(words.as_str())),
        other => panic!("an append with the remote gone answered {other:?}"),
    }
}

#[test]
fn the_profile_names_no_credential_and_writes_only_its_own_refs() {
    let rig = GitRefRig::new();
    let first = promotion(&stable(), 1);
    rig.ledger.append(&stable(), &first, None).unwrap();
    rig.ledger.chain(&stable()).unwrap();
    let refs = rig
        .scratch
        .repo
        .git(&["for-each-ref", "--format=%(refname)", "refs/timber"]);
    assert_eq!(
        refs.lines().collect::<Vec<_>>(),
        ["refs/timber/fetched/stable", "refs/timber/ledger/stable"]
    );
    let config = rig.scratch.repo.git(&["config", "--local", "--list"]);
    assert!(!config.contains("credential"), "{config}");
}
