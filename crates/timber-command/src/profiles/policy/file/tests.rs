//! What this profile reads with git: the line of the revisions that change
//! the policy file, and timber's own policy as the tree holds it; and what
//! it reads of a working tree with none. git's
//! answers are held in memory, so no test starts git; the profile's
//! reading with git, and the policy seam's contract over the file, are the
//! contract test's, `tests/end_to_end/policy_file.rs`, and the reading of
//! the file's text is timber-verify's.

use std::collections::BTreeMap;

use timber_seams::{
    AgentRules, AppliedBy, BranchPattern, BuildTask, ChannelId, ChannelName, ClaimKind,
    ComponentName, DeclaredChannel, Ecosystem, InstallationName, OutputName, PromotionPolicy,
    SetupName, TargetProfile, TargetTable, Team,
};

use super::*;
use crate::profiles::run::stand_in::StandIn;

/// The policy file `text` at `revision`, with the shipped fragment beneath
/// it and a trusted root's file at [`ACME`].
fn read(text: &str, revision: &Revision) -> SeamResult<Parsed> {
    read_from(ReadFrom::Revision(revision.clone()), text)
}

/// The policy file `text` as [`read`] reads it, from the tree `from` names.
fn read_from(from: ReadFrom, text: &str) -> SeamResult<Parsed> {
    Parsed::new(
        from,
        Givens::shipped()?,
        Some(text.as_bytes().to_vec()),
        &|path| Ok((path == ACME).then(trusted_root)),
    )
}

/// `ci`, the signer of main's CI job, which may claim a promotion.
fn ci_table() -> String {
    "[signers.ci]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [\"promotion\"]\n\n".into()
}

/// The channel `name` of `component`, or of none.
fn id(component: Option<&str>, name: &str) -> ChannelId {
    ChannelId::new(component.map(ComponentName::new), ChannelName::new(name))
}

/// `channel` of `policy`, bound to no channel, coming after no
/// installation and taking no prerelease.
fn declared(channel: ChannelId, policy: PromotionPolicy) -> DeclaredChannel {
    DeclaredChannel {
        channel,
        policy,
        promotes_from: None,
        after: vec![],
        soak_time: None,
        prereleases: false,
        followers_see: vec![],
    }
}

fn auto(channel: ChannelId) -> DeclaredChannel {
    declared(channel, PromotionPolicy::Auto)
}

fn manual(channel: ChannelId) -> DeclaredChannel {
    declared(channel, PromotionPolicy::Manual)
}

/// `declared`, bound to `to` of its own component.
fn bound(declared: DeclaredChannel, to: &str) -> DeclaredChannel {
    DeclaredChannel {
        promotes_from: Some(ChannelName::new(to)),
        ..declared
    }
}

/// `beta` and `stable` of `component`, as the shipped fragment gives
/// every component them.
fn givens(component: Option<&str>) -> Vec<DeclaredChannel> {
    vec![
        auto(id(component, "beta")),
        bound(manual(id(component, "stable")), "beta"),
    ]
}

/// `channels` sorted as the answer orders them, by name then component.
fn sorted(mut channels: Vec<DeclaredChannel>) -> Vec<DeclaredChannel> {
    channels.sort_by(|a, b| a.channel.cmp(&b.channel));
    channels
}

/// The installation `name` of `component`, following `channel`, waiting
/// on `approvers` where `waits`, with `target`, writing no rules for
/// agents' acts, so they wait as `manual` does on its `approvers`.
fn installation(
    component: Option<&str>,
    name: &str,
    channel: &str,
    waits: bool,
    approvers: &[&str],
    target: Option<(&str, serde_json::Value)>,
) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: id(component, channel),
        waits,
        approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
        target: target.map(|(profile, settings)| TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules {
            policy: PromotionPolicy::Manual,
            approvers: approvers.iter().map(|a| Team::new(*a)).collect(),
            access: None,
        },
    }
}

/// The path of a trusted root's file in the tests' repository.
const ACME: &str = ".config/timber/roots/acme.json";

/// A trusted root naming a certificate authority and a log: Sigstore's
/// public-good root, as the pinned crates carry it.
fn trusted_root() -> Vec<u8> {
    sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT
        .as_bytes()
        .to_vec()
}

/// `[roots.acme]` pinning a trust domain, and `[signers.chuck]` listing the
/// person by their principal's id under it, who may claim a promotion.
fn chuck_under_acme() -> String {
    let domain = "4c1f0e7a5b2d4c1f0e7a5b2d4c1f0e7a5b2d4c1f0e7a5b2d4c1f0e7a5b2d4c1f";
    let person = "7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f";
    format!(
        "[roots.acme]\ndomain = \"sha256:{domain}\"\n\n\
         [signers.chuck]\nkey = \"sha256:{person}@acme\"\nkinds = [\"promotion\"]\n\n"
    )
}

/// [`chuck_under_acme`], and `[roots.authority]` naming the file [`ACME`].
fn chuck_beside_a_roots_file() -> String {
    format!(
        "{}[roots.authority]\ntrusted_root = \"{ACME}\"\n\n",
        chuck_under_acme()
    )
}

/// git over a repository that holds `files`, each by its commit and its
/// path, and whose first-parent line of the policy file is `line`, a
/// commit to a line, oldest first.
fn git_holding(files: BTreeMap<String, Vec<u8>>, line: String) -> StandIn {
    StandIn::new("git", move |call| {
        let args = call.args_text();
        Ok(match args[2].as_str() {
            "rev-parse" => Ran::exited(0, args[5].replace("^{commit}", "\n"), ""),
            "rev-list" => Ran::exited(0, line.clone(), ""),
            "ls-tree" => {
                let id = format!("{}:{}", args[4], args[6]);
                match files.contains_key(&id) {
                    true => Ran::exited(0, format!("100644 blob {id}\t{}\0", args[6]), ""),
                    false => Ran::exited(0, "", ""),
                }
            }
            "cat-file" => Ran::exited(0, files[&args[4]].clone(), ""),
            other => panic!("git {other} asked"),
        })
    })
}

// Requirement: The profile answers the first policy along the first-parent line

/// The first commit lists `ci`, a workflow's key, alone, and a later
/// one lists `chuck` as a member that may claim a promotion: the first
/// policy reached from the head is the later commit, and from the first
/// commit there is none.
#[test]
fn members_added_by_a_later_commit_count_from_that_commit() {
    let (first, members) = (Revision::new("a1"), Revision::new("b2"));
    let at = |revision: &Revision| {
        let text = if *revision == first {
            ci_table()
        } else {
            format!("{}{}", ci_table(), chuck_under_acme())
        };
        read(&text, revision)
    };
    let line = [first.clone(), members.clone()];
    assert_eq!(first_of(&line, &at), Some(members));
    assert_eq!(first_of(&line[..1], &at), None);
}

/// A commit on the line whose file cannot be parsed lets no member claim
/// a promotion, and the first policy is the later commit that lists one.
#[test]
fn a_malformed_file_before_the_first_member_is_passed_over() {
    let (malformed, members) = (Revision::new("a1"), Revision::new("b2"));
    let at = |revision: &Revision| {
        if *revision == malformed {
            return read("[signers.chuck\nkey = ", revision);
        }
        read(&chuck_under_acme(), revision)
    };
    let line = [malformed.clone(), members.clone()];
    assert_eq!(first_of(&line, &at), Some(members));
}

/// A commit on a side branch lists the first member, and its merge brings
/// it onto the first-parent line: the profile lists the line with git's
/// `--first-parent`, oldest first, and answers the merge commit, never
/// reading the side branch's commit.
#[test]
fn a_member_added_on_a_merged_branch_counts_from_the_merge_commit() {
    let first = "a".repeat(40);
    let side = "b".repeat(40);
    let merge = "e".repeat(40);
    let with_chuck = format!("{}{}", ci_table(), chuck_beside_a_roots_file());
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    files.insert(format!("{first}:{POLICY_FILE}"), ci_table().into_bytes());
    for commit in [&side, &merge] {
        files.insert(
            format!("{commit}:{POLICY_FILE}"),
            with_chuck.clone().into_bytes(),
        );
        files.insert(format!("{commit}:{ACME}"), trusted_root());
    }
    let line = format!("{first}\n{merge}\n");
    let git = git_holding(files, line);
    let profile = PolicyFile::new("/nowhere");
    assert_eq!(
        Policy::first_counted(&profile, &Revision::new(&merge)).unwrap(),
        Some(Revision::new(&merge))
    );
    let calls: Vec<Vec<String>> = git.calls().iter().map(|c| c.args_text()).collect();
    assert!(
        calls.iter().any(|args| args[2..]
            == [
                "rev-list",
                "--first-parent",
                "--reverse",
                &merge,
                "--",
                POLICY_FILE
            ]),
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|args| args.contains(&side)),
        "the side branch's commit was read: {calls:?}"
    );
}

// Requirement: The profile answers the signers the file names

/// What the profile answers for its signers at a revision whose policy
/// file is `text`, or that holds none, and that revision.
fn signers_at(text: Option<&str>) -> (Revision, SeamResult<Vec<NamedSigner>>) {
    let at = "a".repeat(40);
    let held = text.map(|text| (format!("{at}:{POLICY_FILE}"), text.as_bytes().to_vec()));
    let _git = git_holding(held.into_iter().collect(), String::new());
    let at = Revision::new(at);
    let answer = Policy::signers(&PolicyFile::new("/nowhere"), &at);
    (at, answer)
}

fn names(signers: &[NamedSigner]) -> Vec<&str> {
    signers.iter().map(|s| s.id.as_str()).collect()
}

/// The file names `main` and then `laptop`, and `beta` asks a verdict of
/// `laptop`'s: the two are answered in that order, `laptop` as the entry
/// that the channel's claim carries.
#[test]
fn the_signers_are_answered_in_the_files_order() {
    let text = format!(
        "{}{}[channels.beta]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n",
        listed_signer("main", &["promotion"], ""),
        listed_signer("laptop", &["provenance", "review"], ""),
    );
    let (at, answer) = signers_at(Some(&text));
    let signers = answer.unwrap();
    assert_eq!(names(&signers), ["main", "laptop"]);
    let beta = read(&text, &at)
        .unwrap()
        .policy_for(&Audience::Channel(id(None, "beta")))
        .unwrap();
    assert_eq!(beta.claims()[0].signers, signers[1..]);
}

/// A `[layout]` that cannot be read answers a layout unreadable, and the
/// signers as they are.
#[test]
fn the_signers_are_answered_though_the_layout_cannot_be_read() {
    let text = format!(
        "{}[layout]\nrequire = [{{ kind = \"provenance\", signers = [\"nobody\"] }}]\n",
        listed_signer("main", &["promotion"], ""),
    );
    let (at, answer) = signers_at(Some(&text));
    let layout = read(&text, &at).unwrap().policy_for(&Audience::Layout);
    assert!(
        matches!(layout, Err(SeamError::Unreadable(_))),
        "{layout:?}"
    );
    assert_eq!(names(&answer.unwrap()), ["main"]);
}

#[test]
fn a_file_that_cannot_be_read_answers_no_signers() {
    let text = "[signers.main\nssh = ";
    let (at, answer) = signers_at(Some(text));
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("answered {answer:?}, not unreadable")
    };
    assert!(u.what.contains(POLICY_FILE), "{u:?}");
    assert!(u.what.contains(at.as_str()), "{u:?}");
    let parsers = text.parse::<toml::Table>().unwrap_err().to_string();
    assert!(
        u.said
            .as_deref()
            .is_some_and(|said| parsers.contains(said) || said.contains(&parsers)),
        "{u:?}"
    );
}

#[test]
fn a_revision_with_no_file_answers_no_signer() {
    assert_eq!(signers_at(None).1, Ok(vec![]));
}

/// git over a line of two commits, `a…` and `b…`, oldest first, whose
/// policy files are `first` and `second`, each beside the file [`ACME`].
fn a_line(first: String, second: String) -> crate::profiles::run::stand_in::StandIn {
    let (a, b) = ("a".repeat(40), "b".repeat(40));
    let line = format!("{a}\n{b}\n");
    let texts = [(a, first), (b, second)];
    crate::profiles::run::stand_in::StandIn::new("git", move |call| {
        let args = call.args_text();
        Ok(match args[2].as_str() {
            "rev-parse" => Ran::exited(0, args[5].replace("^{commit}", "\n"), ""),
            "rev-list" => Ran::exited(0, line.clone(), ""),
            "ls-tree" => {
                let id = format!("{}:{}", args[4], args[6]);
                Ran::exited(0, format!("100644 blob {id}\t{}\0", args[6]), "")
            }
            "cat-file" => {
                let (commit, path) = args[4].split_once(':').expect("a commit and a path");
                let text = &texts.iter().find(|(at, _)| at == commit).unwrap().1;
                let bytes = if path == ACME {
                    trusted_root()
                } else {
                    text.clone().into_bytes()
                };
                Ran::exited(0, bytes, "")
            }
            other => panic!("git {other} asked"),
        })
    })
}

/// The first revision that lists a member is the first policy though its
/// file holds a key that timber does not know, which a later revision
/// removes, a misspelled verifier among them; and its keys are answered.
#[test]
fn unknown_key_in_the_first_policy_moves_it_to_no_later_revision() {
    let (first, head) = (Revision::new("a".repeat(40)), Revision::new("b".repeat(40)));
    for unknown in [
        "[channels.stable]\naprovers = [\"@release\"]\n",
        "[signers.main]\nwrokflow = \"acme\"\nkinds = [\"promotion\"]\n",
    ] {
        let clean = chuck_beside_a_roots_file();
        let _git = a_line(format!("{clean}\n{unknown}"), clean);
        let profile = PolicyFile::new("/nowhere");
        assert_eq!(
            Policy::first_counted(&profile, &head),
            Ok(Some(first.clone())),
            "{unknown}"
        );
        assert_eq!(profile.unknown_keys(&first).unwrap().len(), 1);
        assert!(profile.channels(&first).is_err());
        assert!(Policy::first_counted(&profile, &first).is_err());
        let older = profile.older();
        assert_eq!(older.channels(&first), profile.channels(&head));
        assert_eq!(older.first_counted(&first), Ok(Some(first.clone())));
    }
}

// Requirement: timber check reads the checkout's policy alone

/// A host key's listing, as a policy names one.
const LAPTOP_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop";

/// The two signers, the laptop's key and the box's.
fn signers() -> String {
    format!(
        "[signers.laptop]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n\n\
         [signers.box]\nssh = \"ssh-ed25519 BBBB\"\nkinds = [\"verdict\"]\nchecks = [\"cli:test\", \"core:test\"]\n\n"
    )
}

/// `items` as a TOML list of strings.
fn quoted<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(|i| format!("\"{i}\"")).collect();
    format!("[{}]", items.join(", "))
}

/// `[signers.<name>]`, listed by an SSH key of its own, claiming `kinds`,
/// then `line`.
fn listed_signer(name: &str, kinds: &[&str], line: &str) -> String {
    format!(
        "[signers.{name}]\nssh = \"ssh-ed25519 {name}\"\nkinds = {}\n{line}\n",
        quoted(kinds.iter().copied())
    )
}

/// `files`, each by its path in the repository, written in a new working
/// tree, which no test commits.
fn working_tree(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let tree = tempfile::tempdir().unwrap();
    for (path, bytes) in files {
        let path = tree.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    tree
}

fn stated_in(tree: &tempfile::TempDir) -> SeamResult<Stated> {
    PolicyFile::new("/nowhere").stated_in(tree.path())
}

/// What the policy file `text`, beside `files`, states at a landed
/// revision: each part is the seam's answer, all of them unreadable alike
/// where the file cannot be read there.
fn landed(text: &str, files: &[(&str, &[u8])]) -> Stated {
    let at = Revision::new(OWN_AT);
    let read = Parsed::new(
        ReadFrom::Revision(at.clone()),
        Givens::shipped().unwrap(),
        Some(text.as_bytes().to_vec()),
        &|path| {
            let held = files.iter().find(|(held, _)| *held == path);
            Ok(held.map(|(_, bytes)| bytes.to_vec()))
        },
    );
    match read {
        Ok(read) => Stated::at(&read, &at),
        Err(not) => Stated {
            declarations: Err(not.clone()),
            installations: Err(not.clone()),
            acceptance: Err(not.clone()),
            channels: vec![],
            action: Err(not.clone()),
            secrets: Err(not.clone()),
            tools: Err(not),
        },
    }
}

/// What each part of `stated` that is unreadable says, each with what it
/// names, in the reading's order.
fn refusals(stated: Stated) -> Vec<(String, String)> {
    let mut refused = vec![
        stated.declarations.err(),
        stated.installations.err(),
        stated.tools.err(),
        stated.acceptance.err(),
    ];
    refused.extend(stated.channels.into_iter().map(Result::err));
    refused.push(stated.action.err());
    refused.push(stated.secrets.err());
    refused
        .into_iter()
        .flatten()
        .filter_map(|not| match not {
            SeamError::Unreadable(u) => Some((u.what, u.said.unwrap())),
            _ => None,
        })
        .collect()
}

/// One tree, committed and checked out, whose policy file is `text`,
/// beside `files`: each refusal of the one and of the other says the same
/// words, the revision's naming it and the checkout's none; answers those
/// words.
fn stated_alike(text: &str, files: &[(&str, &[u8])]) -> Vec<String> {
    let at = Revision::new(OWN_AT);
    let mut tree = files.to_vec();
    tree.push((POLICY_FILE, text.as_bytes()));
    let tree = working_tree(&tree);

    let mut landed = refusals(landed(text, files));
    let mut here = match stated_in(&tree) {
        Ok(stated) => refusals(stated),
        Err(SeamError::Unreadable(u)) => vec![(u.what, u.said.unwrap())],
        Err(other) => panic!("answered {other:?}, not unreadable"),
    };
    landed.dedup();
    here.dedup();
    let named = format!("{POLICY_FILE} at {at}");
    assert!(landed.iter().all(|(what, _)| *what == named), "{landed:?}");
    assert!(here.iter().all(|(what, _)| what == POLICY_FILE), "{here:?}");
    let words =
        |refused: Vec<(String, String)>| refused.into_iter().map(|r| r.1).collect::<Vec<_>>();
    let here = words(here);
    assert_eq!(here, words(landed));
    here
}

#[test]
fn stated_in_says_the_revisions_words_of_a_bad_installation() {
    let said = stated_alike(
        "[installations.live]\nchannel = \"stable\"\nruns = { ci = \"jenkins\" }\n",
        &[],
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("[installations.live]"), "{said:?}");
    assert!(said[0].contains("runs.ci"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_bad_workflow() {
    let said = stated_alike("[workflow]\naction = \"v1\"\n", &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("[workflow] action"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_bad_secrets() {
    let said = stated_alike(
        "[secrets]\nstore = \"vault://ci:SECRET@vault.acme.dev/kv\"\nsign_in = []\n",
        &[],
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("[secrets] store holds a password"),
        "{said:?}"
    );
    assert!(!said[0].contains("SECRET"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_claim_by_a_signer_not_named() {
    let claim = "require = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";
    let said = stated_alike(&format!("[acceptance]\n{claim}"), &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("[acceptance]"), "{said:?}");
    assert!(said[0].contains("laptop"), "{said:?}");
    let said = stated_alike(
        &format!("[channels.stable]\n{claim}\n[installations.live]\nchannel = \"stable\"\n"),
        &[],
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("[channels.stable]"), "{said:?}");
}

#[test]
fn stated_in_says_the_revisions_words_of_a_roots_file() {
    assert_eq!(
        stated_alike(&chuck_beside_a_roots_file(), &[(ACME, &trusted_root())]),
        [""; 0]
    );
    let said = stated_alike(&chuck_beside_a_roots_file(), &[(ACME, b"{}")]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("no trusted root"), "{said:?}");
    let elsewhere = chuck_beside_a_roots_file().replace(ACME, "roots/none.json");
    let said = stated_alike(&elsewhere, &[]);
    assert!(
        said[0].contains("holds no file roots/none.json"),
        "{said:?}"
    );
}

/// A report signer's list of installations is judged in a checkout as at a
/// revision, and so is a soak by a signer that does not count for its
/// installation.
#[test]
fn stated_in_says_the_revisions_words_of_a_signers_installations() {
    let staging = "[installations.staging]\nchannel = \"stable\"\n\n";
    let mac = |entry: &str| {
        let line = format!("installations = [\"{entry}\"]\n");
        format!("{staging}{}", listed_signer("mac", &["report"], &line))
    };
    assert_eq!(stated_alike(&mac("staging"), &[]), [""; 0]);
    let said = stated_alike(&mac("prod"), &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("[signers.mac] installations names prod,"),
        "{said:?}"
    );
    let soak = format!(
        "{}[installations.next]\nchannel = \"beta\"\n\n\
         [channels.stable]\nrequire = [{{ kind = \"report\", installation = \"next\", soak_time = \"48h\", signers = [\"mac\"] }}]\n",
        mac("staging")
    );
    let said = stated_alike(&soak, &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("[channels.stable] requires a soak of next by mac,"),
        "{said:?}"
    );
}

#[test]
fn stated_in_states_what_the_revision_does() {
    let text = format!(
        "{}[acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"laptop\"] }}]\n\n\
         [installations.live]\nchannel = \"stable\"\n\n[installations.next]\nchannel = \"beta\"\n",
        signers()
    );
    let landed = landed(&text, &[]);
    assert_eq!(landed.channels.len(), 2);
    let tree = working_tree(&[(POLICY_FILE, text.as_bytes())]);
    assert_eq!(stated_in(&tree), Ok(landed));
}

#[test]
fn stated_in_a_tree_with_no_policy_is_absent_naming_the_file() {
    let Err(SeamError::Absent(a)) = stated_in(&working_tree(&[])) else {
        panic!("a tree with no policy file is not absent")
    };
    assert!(a.what.starts_with(POLICY_FILE), "{}", a.what);
}

/// A policy that is a symbolic link is its link's text, as git holds it,
/// and a root's file beneath a linked folder is none, whatever each points
/// at: the signers and the acceptance are unreadable in the root's words.
#[cfg(unix)]
#[test]
fn stated_in_reads_a_symbolic_link_by_its_text() {
    use std::os::unix::fs::symlink;
    let tree = working_tree(&[(".config/policy.toml", b"")]);
    symlink("policy.toml", tree.path().join(POLICY_FILE)).unwrap();
    let words = |text: &str| match read(text, &Revision::new(OWN_AT)) {
        Err(SeamError::Unreadable(u)) => u.said,
        _ => panic!("{text:?} reads"),
    };
    match stated_in(&tree) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said, words("policy.toml")),
        other => panic!("answered {other:?}, not unreadable"),
    }

    let text = chuck_beside_a_roots_file().replace(ACME, "roots/acme.json");
    let tree = working_tree(&[
        (POLICY_FILE, text.as_bytes()),
        ("elsewhere/acme.json", &trusted_root()),
    ]);
    symlink("elsewhere", tree.path().join("roots")).unwrap();
    let read = PolicyFile::new("/nowhere").read_in(tree.path()).unwrap();
    let not = match read.signers {
        Err(SeamError::Unreadable(u)) => u,
        other => panic!("answered {other:?}, not unreadable"),
    };
    let said = not.said.as_deref().unwrap();
    assert!(said.contains("holds no file roots/acme.json"), "{said}");
    assert_eq!(read.stated.acceptance, Err(SeamError::Unreadable(not)));
    assert_eq!(stated_in(&tree), Ok(read.stated));
}

/// The policy file `text` in a working tree, its parts each answered.
fn read_in(text: &str) -> InCheckout {
    let tree = working_tree(&[(POLICY_FILE, text.as_bytes())]);
    PolicyFile::new("/nowhere").read_in(tree.path()).unwrap()
}

const PATTERN: &str = "[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n";

#[test]
fn read_in_answers_the_patterns_and_the_signers_in_the_files_order() {
    let read = read_in(&format!(
        "{PATTERN}[signers.zoe]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"verdict\"]\n\n\
         [signers.amy]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n"
    ));
    let patterns = read.patterns.unwrap();
    assert_eq!(patterns.len(), 1, "{patterns:?}");
    assert_eq!(patterns[0].branches.prefix(), "bolt");
    let signers = read.signers.unwrap();
    let named: Vec<&str> = signers.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(named, ["zoe", "amy"]);
    assert_eq!(signers[0].kinds, [ClaimKind::Verdict]);
}

/// The claims of acceptance name signers, so they are unreadable in the
/// signer's words even where the file requires none, and the file is
/// refused; the declarations, the installations, the patterns and the
/// action stand.
#[test]
fn read_in_a_signer_that_cannot_be_read_hides_no_other_part() {
    let read = read_in(&format!(
        "{PATTERN}[signers.laptop]\nkinds = [\"verdict\"]\n\n\
         [installations.live]\nchannel = \"stable\"\n"
    ));
    let not = read.signers.unwrap_err();
    assert!(not.to_string().contains("[signers.laptop]"), "{not}");
    assert_eq!(read.stated.acceptance, Err(not.clone()));
    assert_eq!(read.stated.channels, [Err(not)]);
    assert_eq!(read.patterns.unwrap().len(), 1);
    assert_eq!(read.stated.installations.unwrap().len(), 1);
    assert_eq!(read.stated.action, Ok(None));
    read.stated.declarations.unwrap();
}

#[test]
fn read_in_a_pattern_that_cannot_be_read_hides_no_signer() {
    let read = read_in(&format!(
        "[channels.\"alpha/*\"]\nbranches = \"bolt\"\n\n\
         [signers.amy]\nssh = \"{LAPTOP_KEY}\"\nkinds = [\"provenance\"]\n"
    ));
    let not = read.patterns.unwrap_err();
    assert!(not.to_string().contains("alpha/*"), "{not}");
    assert_eq!(read.signers.unwrap().len(), 1);
}

// Requirement: The workflow's policy is read from the working tree

/// A scratch folder that is no git repository, with each of `files`
/// written at its path, and the profile over it. Every answer from it is
/// read with no git and no commit.
fn checkout(files: &[(&str, &[u8])]) -> (tempfile::TempDir, PolicyFile) {
    let tree = working_tree(files);
    let policy = PolicyFile::new(tree.path());
    (tree, policy)
}

/// The workflow's policy of a checkout that holds `files`, which is
/// unreadable: what could not be read, and the words said of it.
fn unreadable_checkout(files: &[(&str, &[u8])]) -> (String, String) {
    let (_dir, policy) = checkout(files);
    match policy.workflow() {
        Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The commit of timber's action a fix's build is named by.
const FIX_BUILD: &str = "fabbb83656819180dfba44bc2a50f23e4aa0e7ed";

/// A file not committed declares the workflow's policy: its pattern, its
/// installation and the commit of timber's action
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn the_workflows_policy_is_the_working_trees_file_not_committed() {
    let text = format!(
        "[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n\
         [installations.cache]\nchannel = \"beta\"\nruns = {{ ci = \"github-actions\" }}\n\n\
         [workflow]\naction = \"{FIX_BUILD}\"\n"
    );
    let (_dir, policy) = checkout(&[(POLICY_FILE, text.as_bytes())]);
    let answer = policy.workflow().unwrap();
    assert_eq!(
        answer.patterns,
        [ChannelPattern {
            component: None,
            name: "alpha/*".into(),
            branches: BranchPattern::new("bolt/*"),
        }]
    );
    let [cache] = answer.installations.as_slice() else {
        panic!("{:?}", answer.installations)
    };
    assert_eq!(cache.name.as_str(), "cache");
    assert_eq!(cache.channel, id(None, "beta"));
    assert_eq!(
        cache.applied_by,
        Some(AppliedBy::Ci("github-actions".into()))
    );
    assert_eq!(answer.action, Some(ActionCommit::new(FIX_BUILD)));
}

/// A working tree with no policy file declares nothing, and is not
/// absent.
#[test]
fn the_workflows_policy_is_empty_where_the_working_tree_holds_no_file() {
    let (_dir, policy) = checkout(&[]);
    assert_eq!(policy.workflow(), Ok(WorkflowPolicy::default()));
}

/// A policy file that is there and cannot be read, here a folder, is
/// unreadable, never a policy that declares nothing.
#[test]
fn the_workflows_policy_of_a_file_that_cannot_be_read_is_unreadable() {
    let (what, said) = unreadable_checkout(&[(&format!("{POLICY_FILE}/held"), b"")]);
    assert_eq!(what, format!("{POLICY_FILE} in the checkout"));
    assert!(!said.is_empty());
}

/// A root file is read from the working tree beside the policy, and one
/// the checkout lacks is unreadable naming the policy file, the checkout,
/// its table and its path.
#[test]
fn the_workflows_policy_reads_each_root_from_the_working_tree() {
    let text = chuck_beside_a_roots_file();
    let (_dir, policy) = checkout(&[(POLICY_FILE, text.as_bytes()), (ACME, &trusted_root())]);
    assert_eq!(policy.workflow(), Ok(WorkflowPolicy::default()));

    let (what, said) = unreadable_checkout(&[(POLICY_FILE, text.as_bytes())]);
    assert_eq!(what, format!("{POLICY_FILE} in the checkout"));
    assert!(said.contains("[roots.authority]"), "{said}");
    assert!(
        said.contains(&format!("the checkout holds no file {ACME}")),
        "{said}"
    );
}

// Requirement (releases): timber and its site are the components of
// timber's policy

/// timber's own policy, `.config/timber.toml`, as the tree holds it: the
/// file that the publish in timber.yml's job reads at each landing.
const TIMBERS_OWN: &str = include_str!("../../../../../../.config/timber.toml");

/// The revision timber's own policy is read at.
const OWN_AT: &str = "c0ffee0000000000000000000000000000000000";

mod timbers_own;

/// timber's own table, which still writes `assets` under
/// `[installations]`, answers `files` with each archive of the release.
#[test]
fn assets_of_timbers_own_github_release_answer_as_files() {
    let policy = read(TIMBERS_OWN, &Revision::new(OWN_AT)).unwrap();
    let installations = policy.installations().unwrap();
    let github = installations
        .iter()
        .find(|i| i.name.as_str() == "github")
        .and_then(|i| i.target.as_ref())
        .expect("timber's policy declares github and its target");
    assert_eq!(github.profile.as_str(), "github_release");
    assert_eq!(
        github.settings["files"],
        serde_json::json!([
            "timber-x86_64-linux.tar.gz",
            "timber-aarch64-linux.tar.gz",
            "timber-aarch64-darwin.tar.gz",
        ])
    );
    assert_eq!(github.settings.get("assets"), None);
}

/// timber's own policy reads whole: every question the seam is asked of
/// it answers, and it declares the component `timber` with its three
/// archives, each packed as `file` and made by its dist task, the
/// component `site` with its archive made by `site:release`, the bump
/// keys it names read, the installation `github` of `timber` on `beta`,
/// applied by GitHub Actions through the target `github_release`, the
/// installation `live` of `site`, applied by GitHub Actions under proto
/// through `cloudflare_workers`, `beta` and `stable` as given for each
/// component, and no commit of timber's action, since timber.yml names it
/// at `v1` (the change timbers-github-release-follows-beta,
/// a-site-is-a-component-that-timber-publishes-and-applies,
/// a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build). The publish
/// runs a released timber, and this holds the tree's timber to the same
/// file, so a key that timber refuses fails before it lands.
#[test]
fn timbers_own_policy_reads() {
    let at = Revision::new(OWN_AT);
    let policy = read(TIMBERS_OWN, &at).unwrap();
    for audience in [Audience::Acceptance, Audience::Layout] {
        if let Err(e) = policy.policy_for(&audience) {
            panic!("{audience:?}: {e:?}");
        }
    }
    let channels = policy.channels().unwrap().in_force;
    let mut given = givens(Some("site"));
    given.extend(givens(Some("timber")));
    assert_eq!(channels, sorted(given));
    for channel in &channels {
        if let Err(e) = policy.policy_for(&Audience::Channel(channel.channel.clone())) {
            panic!("{}: {e:?}", channel.channel);
        }
    }
    policy.cache_kept().unwrap();

    let declared = policy.declarations().unwrap();
    let names: Vec<&str> = declared
        .components
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["timber", "site"], "timber's components");
    let timber = &declared.components[0];
    let site = &declared.components[1];
    let archives = [
        "timber-x86_64-linux.tar.gz",
        "timber-aarch64-linux.tar.gz",
        "timber-aarch64-darwin.tar.gz",
    ];
    assert_eq!(
        timber.outputs,
        archives.map(OutputName::new).to_vec(),
        "timber's outputs"
    );
    assert_eq!(timber.prefix, "v");
    assert_eq!(
        site.outputs,
        [OutputName::new("timber-site.tar.gz")],
        "the site's outputs"
    );
    assert_eq!(site.prefix, "site-v");
    for (component, archive, task) in [
        (timber, archives[0], "cli:dist-x86_64-linux"),
        (timber, archives[1], "cli:dist-aarch64-linux"),
        (timber, archives[2], "cli:dist-aarch64-darwin"),
        (site, "timber-site.tar.gz", "site:release"),
    ] {
        let output = OutputName::new(archive);
        assert_eq!(
            declared.task_of(&output).task,
            Some(BuildTask::new(task)),
            "{archive}'s task"
        );
        assert_eq!(
            declared
                .projection_of(&component.name, &output)
                .map(Ecosystem::as_str),
            Some("file"),
            "{archive}'s ecosystem"
        );
    }

    let mut live = installation(
        Some("site"),
        "live",
        "beta",
        false,
        &[],
        Some((
            "cloudflare_workers",
            serde_json::json!({
                "folder": "site",
                "archive": "timber-site.tar.gz",
                "credentials": { "CLOUDFLARE_API_TOKEN": "CLOUDFLARE_SITES" },
            }),
        )),
    );
    live.applied_by = Some(AppliedBy::Ci("github-actions".into()));
    live.setup = vec![SetupName::new("proto")];
    let mut github = installation(
        Some("timber"),
        "github",
        "beta",
        false,
        &[],
        Some((
            "github_release",
            serde_json::json!({ "credential": "TIMBER_RELEASES", "files": archives }),
        )),
    );
    github.applied_by = Some(AppliedBy::Ci("github-actions".into()));
    let installations = policy.installations().unwrap();
    let github_at = installations
        .iter()
        .find(|i| i.name.as_str() == "github")
        .expect("timber's policy declares github");
    let live_at = installations
        .iter()
        .find(|i| i.name.as_str() == "live")
        .expect("timber's policy declares live");
    assert_eq!(installations.len(), 2, "{installations:?}");
    assert_eq!(
        (
            &live_at.name,
            &live_at.channel,
            &live_at.target,
            &live_at.applied_by,
            &live_at.setup
        ),
        (
            &live.name,
            &live.channel,
            &live.target,
            &live.applied_by,
            &live.setup
        )
    );
    assert_eq!(
        (&github_at.name, &github_at.target, &github_at.applied_by),
        (&github.name, &github.target, &github.applied_by)
    );
    assert_eq!(
        policy.workflow_action(),
        Ok(None),
        "timber's policy names no [workflow] action"
    );
}
