//! A recorder of sluice's landings, for a landing a test must stage with
//! a given build identity, or a given judging revision, which no real
//! sluice landing can be told: landing commits on the branch checked out,
//! each with the revision before it and its entry's head as its parents
//! and carrying sluice's trailers, `Sluice-Tested` and `Sluice-Judged-At`
//! among them, and run records as sluice v0.37.0 writes them, signed by `ssh-keygen -Y sign -n sluice-run` over DSSE's
//! pre-authentication encoding, each signer's key its own and its key id
//! the key's `SHA256:` fingerprint, added to `refs/sluice/runs/<signer>`.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Serialize;
use timber_seams::{Digest, IN_TOTO};

use super::{git_command, ssh_keygen, Repo, MAIN};

/// One result of a run, as the recorder records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub check: String,
    pub key: String,
    /// `pass` or `fail`, as sluice writes an outcome.
    pub outcome: String,
    /// The file that the check made, `<key>.tar.gz`, by its digest.
    pub file: Option<Digest>,
    /// Whether sluice replayed it from an earlier pass of its key.
    pub replayed: bool,
}

impl Ran {
    pub fn new(check: &str, key: &str, outcome: &str) -> Ran {
        Ran {
            check: check.into(),
            key: key.into(),
            outcome: outcome.into(),
            file: None,
            replayed: false,
        }
    }

    /// A pass of `check` replayed from one that ran on `key`.
    pub fn replayed(check: &str, key: &str) -> Ran {
        Ran {
            replayed: true,
            ..Ran::new(check, key, "pass")
        }
    }

    /// A pass of `check` that made the file at `digest`.
    pub fn made(check: &str, key: &str, digest: &Digest) -> Ran {
        Ran {
            file: Some(digest.clone()),
            ..Ran::new(check, key, "pass")
        }
    }

    /// The name of the file that the check made, and its digest in hex.
    fn file(&self) -> Option<(String, String)> {
        let digest = self.file.as_ref()?;
        Some((format!("{}.tar.gz", self.key), digest.hex().into()))
    }
}

/// A landing the recorder made: its commits, oldest first, and the
/// combination whose verdict they name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    pub commits: Vec<String>,
    pub combination: String,
}

// sluice's statement and envelope, their fields in the order sluice
// writes them (sluice `signing/statement.rs`, `signing/dsse.rs`).

#[derive(Serialize)]
struct Statement<'a> {
    #[serde(rename = "_type")]
    statement: &'a str,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: &'a str,
    predicate: Run<'a>,
}

#[derive(Serialize)]
struct Subject {
    name: String,
    digest: BTreeMap<String, String>,
}

impl Subject {
    fn new(name: String, sha256: &str) -> Subject {
        Subject {
            name,
            digest: [("sha256".to_string(), sha256.to_string())].into(),
        }
    }
}

#[derive(Serialize)]
struct Run<'a> {
    results: Vec<RunResult<'a>>,
    claims: Claims<'a>,
    branch: &'a str,
    combination: &'a str,
    at: &'a str,
}

#[derive(Serialize)]
struct RunResult<'a> {
    check: &'a str,
    key: &'a str,
    outcome: &'a str,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    files: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    replayed: bool,
}

#[derive(Serialize)]
struct Claims<'a> {
    executor: &'a str,
    confined: bool,
    system: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Envelope {
    payload: String,
    payload_type: String,
    signatures: Vec<Signature>,
}

#[derive(Serialize)]
struct Signature {
    keyid: String,
    sig: String,
}

/// sluice's landings in a repository, on the branch checked out in it, and
/// its run records on the repository's remote.
pub struct Recorder {
    repo: Repo,
    remote: bool,
    keys: PathBuf,
    next: Cell<u64>,
    dated: Cell<Option<u64>>,
}

impl Recorder {
    /// sluice's landings in `repo`, each pushed to its remote `origin` when
    /// `remote`, and on the repository's own branches alone otherwise; each
    /// signer's key kept under `keys`.
    pub fn new(repo: &Repo, remote: bool, keys: &Path) -> Recorder {
        fs::create_dir_all(keys).unwrap();
        Recorder {
            repo: repo.clone(),
            remote,
            keys: keys.to_path_buf(),
            next: Cell::new(1),
            dated: Cell::new(None),
        }
    }

    /// Each landing commit from here on dated `at`, in seconds since the Unix
    /// epoch, where a landing else has the date of every scratch commit.
    pub fn date(&self, at: u64) {
        self.dated.set(Some(at));
    }

    fn number(&self) -> u64 {
        let n = self.next.get();
        self.next.set(n + 1);
        n
    }

    /// The branch checked out, moved to `to`, and pushed where a remote is
    /// bound.
    fn move_to(&self, to: &str) {
        self.repo.git(&["reset", "-q", "--hard", to]);
        if self.remote {
            let branch = self.repo.git(&["symbolic-ref", "--short", "HEAD"]);
            self.repo.git(&["push", "-q", "origin", &branch]);
        }
    }

    /// An entry's head, committed with `message` over the branch's head and
    /// off its line: everything written, and a file of its own.
    pub fn entry(&self, message: &str) -> String {
        let n = self.number();
        self.repo.write(&format!("entries/{n}.txt"), &n.to_string());
        self.repo.git(&["add", "-A"]);
        let tree = self.repo.git(&["write-tree"]);
        let head = self
            .repo
            .git(&["commit-tree", &tree, "-p", "HEAD", "-m", message]);
        self.repo.git(&["reset", "-q", "--hard", "HEAD"]);
        head
    }

    /// A landing of `entries` submissions in one push, as sluice lands
    /// them, each landing commit naming the revision the push moves the
    /// branch from as the one whose gate judged it; the branch moved only
    /// where `done`.
    pub fn land(&self, entries: usize, done: bool) -> Landed {
        let from = self.repo.head();
        let entries: Vec<String> = (0..entries)
            .map(|n| self.entry(&format!("feat: entry {n}")))
            .collect();
        let entries: Vec<&str> = entries.iter().map(String::as_str).collect();
        self.land_entries(&entries, done, &[&from])
    }

    /// [`Recorder::land`] on `branch`, cut from `main`'s head where the
    /// repository does not hold it yet, and `main` checked out after.
    pub fn land_on(&self, branch: &str, entries: usize, done: bool) -> Landed {
        self.on(branch, || self.land(entries, done))
    }

    /// What `land` lands with `branch` checked out, cut from `main`'s head
    /// where the repository does not hold it yet, and `main` checked out after.
    pub fn on<T>(&self, branch: &str, land: impl FnOnce() -> T) -> T {
        if branch == MAIN {
            return land();
        }
        let held = self
            .repo
            .git(&["for-each-ref", &format!("refs/heads/{branch}")]);
        if held.is_empty() {
            self.bolt(branch, MAIN);
        } else {
            self.repo.git(&["checkout", "-q", branch]);
        }
        let landed = land();
        self.repo.git(&["checkout", "-q", MAIN]);
        landed
    }

    /// A landing of `entries`, each an entry's head, in one push: a
    /// candidate combination tested, then one commit for each entry, its
    /// parents the revision before it and the entry's head, carrying
    /// sluice's trailers and a `Sluice-Judged-At` for each of `judged_at`;
    /// the branch moved to the last, and pushed where a remote is bound,
    /// only where `done`.
    pub fn land_entries(&self, entries: &[&str], done: bool, judged_at: &[&str]) -> Landed {
        self.land_naming(entries, done, judged_at, &[])
    }

    /// A landing of one submission whose commit carries a
    /// `Sluice-Signed-Result` for each of `results`; its revision.
    pub fn land_with(&self, results: &[&str]) -> String {
        let from = self.repo.head();
        let entry = self.entry("feat: an entry");
        self.land_naming(&[&entry], true, &[&from], results)
            .commits
            .remove(0)
    }

    fn land_naming(
        &self,
        entries: &[&str],
        done: bool,
        judged_at: &[&str],
        results: &[&str],
    ) -> Landed {
        let combination = self.repo.git(&[
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            "HEAD",
            "-m",
            "a candidate",
        ]);
        let judged: String = judged_at
            .iter()
            .map(|at| format!("\nSluice-Judged-At: {at}"))
            .collect();
        let results: String = results
            .iter()
            .map(|result| format!("\nSluice-Signed-Result: {result}"))
            .collect();
        let mut before = self.repo.head();
        let mut commits = Vec::new();
        for entry in entries {
            let id = self.number();
            let tree = self
                .repo
                .git(&["merge-tree", "--write-tree", &before, entry]);
            before = self.commit_tree(&[
                &tree,
                "-p",
                &before,
                "-p",
                entry,
                "-m",
                &format!(
                    "chore(land): #{id} unit/{id}\n\n\
                     Sluice-Submission: {id}\n\
                     Sluice-From: unit/{id} (unit/{id})\n\
                     Sluice-Tested: {combination}\n\
                     Sluice-Result: passed (1 run, 0 replayed){judged}{results}"
                ),
            ]);
            commits.push(before.clone());
        }
        if done {
            self.move_to(&before);
        }
        Landed {
            commits,
            combination,
        }
    }

    /// `git commit-tree` of `args` at the landings' date.
    fn commit_tree(&self, args: &[&str]) -> String {
        let mut git = git_command();
        if let Some(at) = self.dated.get() {
            git.env("GIT_COMMITTER_DATE", format!("@{at} +0000"));
        }
        let git = git.arg("-C").arg(&self.repo.path).arg("commit-tree");
        let out = git.args(args).output().unwrap();
        assert!(out.status.success(), "git commit-tree {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// A commit of one parent and no trailer that an owner pushes onto the
    /// branch, outside sluice.
    pub fn owners_push(&self) -> String {
        let pushed = self.entry("fix: pushed outside sluice");
        self.move_to(&pushed);
        pushed
    }

    /// The bolt `name` cut at `revision` and checked out, so the next
    /// landing is the bolt's.
    pub fn bolt(&self, name: &str, revision: &str) {
        self.repo.git(&["checkout", "-q", "-b", name, revision]);
        self.move_to(revision);
    }

    /// A log of `main` at `refs/sluice/state/main` on the remote, as a
    /// sluice that pushed its records kept one.
    pub fn push_log(&self, log: &str) {
        let log = self.blob(log.as_bytes());
        let tree = self.tree(None, &[("log.jsonl", &log)]);
        let commit = self
            .repo
            .git(&["commit-tree", &tree, "-m", "main's records"]);
        self.repo.git(&[
            "push",
            "-q",
            "origin",
            &format!("+{commit}:refs/sluice/state/{MAIN}"),
        ]);
    }

    /// The key `signer` signs with, made the first time, and its key id.
    pub fn key(&self, signer: &str) -> (PathBuf, String) {
        let key = self.keys.join(signer);
        if !key.exists() {
            let out = Command::new(ssh_keygen())
                .args(["-q", "-t", "ed25519", "-N", "", "-C", signer, "-f"])
                .arg(&key)
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
        }
        let out = Command::new(ssh_keygen())
            .args(["-l", "-E", "sha256", "-f"])
            .arg(key.with_extension("pub"))
            .output()
            .unwrap();
        let listed = String::from_utf8(out.stdout).unwrap();
        let keyid = listed.split_whitespace().nth(1).unwrap().to_string();
        (key, keyid)
    }

    /// The public key `signer` signs with, as an allowed-signers line
    /// names it.
    pub fn public_key(&self, signer: &str) -> String {
        let (key, _) = self.key(signer);
        let text = fs::read_to_string(key.with_extension("pub")).unwrap();
        text.split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A run of `results` on `system` for `combination`, signed by
    /// `signer` as sluice signs it, added to `refs/sluice/runs/<signer>`
    /// at `<combination>/<system or any>/<16 hex>.json`; answers the
    /// record's path and its bytes.
    pub fn record(
        &self,
        signer: &str,
        combination: &str,
        system: &str,
        results: &[Ran],
    ) -> (String, Vec<u8>) {
        let bytes = self.sign(signer, combination, system, results);
        let path = format!(
            "{combination}/{}/{}.json",
            if system.is_empty() { "any" } else { system },
            &Digest::of(&bytes).hex()[..16]
        );
        self.add(signer, &path, &bytes);
        (path, bytes)
    }

    /// A run of `results` on `system` for `combination`, signed by `signer`
    /// as sluice signs it and recorded nowhere: with no word of a push, as a
    /// run signed before its push is.
    pub fn sign(&self, signer: &str, combination: &str, system: &str, results: &[Ran]) -> Vec<u8> {
        let payload = Recorder::statement(combination, system, results);
        let (key, keyid) = self.key(signer);
        let mut pae = format!("DSSEv1 {} {IN_TOTO} {} ", IN_TOTO.len(), payload.len()).into_bytes();
        pae.extend_from_slice(&payload);
        let signed = self.keys.join(format!("{signer}.pae"));
        fs::write(&signed, &pae).unwrap();
        let _ = fs::remove_file(signed.with_extension("pae.sig"));
        let out = Command::new(ssh_keygen())
            .args(["-q", "-Y", "sign", "-n", "sluice-run", "-f"])
            .arg(&key)
            .arg(&signed)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let sig = fs::read(signed.with_extension("pae.sig")).unwrap();
        serde_json::to_vec(&Envelope {
            payload: STANDARD.encode(&payload),
            payload_type: IN_TOTO.into(),
            signatures: vec![Signature {
                keyid,
                sig: STANDARD.encode(sig),
            }],
        })
        .unwrap()
    }

    /// The statement that [`Recorder::sign`] signs.
    pub fn statement(combination: &str, system: &str, results: &[Ran]) -> Vec<u8> {
        let statement = Statement {
            statement: "https://in-toto.io/Statement/v1",
            subject: results
                .iter()
                .flat_map(|r| {
                    let file = r.file().map(|(name, hex)| Subject::new(name, &hex));
                    let check = Subject::new(format!("{}@{system}", r.check), &r.key);
                    std::iter::once(check).chain(file)
                })
                .collect(),
            predicate_type: "https://agentplot.github.io/sluice/run/v1",
            predicate: Run {
                results: results
                    .iter()
                    .map(|r| RunResult {
                        check: &r.check,
                        key: &r.key,
                        outcome: &r.outcome,
                        files: r.file().into_iter().collect(),
                        replayed: r.replayed,
                    })
                    .collect(),
                claims: Claims {
                    executor: "process",
                    confined: false,
                    system,
                },
                branch: MAIN,
                combination,
                at: "2026-10-19T12:00:00Z",
            },
        };
        serde_json::to_vec(&statement).unwrap()
    }

    /// `bytes` added at `path` to `refs/sluice/runs/<signer>` on the
    /// remote, on top of what it holds, as sluice adds a record.
    pub fn add(&self, signer: &str, path: &str, bytes: &[u8]) {
        let name = format!("refs/sluice/runs/{signer}");
        let listed = self.repo.git(&["ls-remote", "origin", &name]);
        let tip = listed.split_whitespace().next().map(str::to_string);
        if let Some(tip) = &tip {
            self.repo.git(&["fetch", "-q", "origin", &name]);
            assert_eq!(self.repo.git(&["rev-parse", "FETCH_HEAD"]), *tip);
        }
        let blob = self.blob(bytes);
        let tree = self.tree(tip.as_deref(), &[(path, &blob)]);
        let mut args = vec!["commit-tree", tree.as_str(), "-m", "runs"];
        if let Some(tip) = &tip {
            args.extend(["-p", tip.as_str()]);
        }
        let commit = self.repo.git(&args);
        self.repo
            .git(&["push", "-q", "origin", &format!("{commit}:{name}")]);
    }

    fn blob(&self, bytes: &[u8]) -> String {
        let file = self.keys.join("blob");
        fs::write(&file, bytes).unwrap();
        self.repo
            .git(&["hash-object", "-w", file.to_str().unwrap()])
    }

    /// The tree of `base` with each of `files` put at its path.
    fn tree(&self, base: Option<&str>, files: &[(&str, &String)]) -> String {
        let index = self.keys.join("index");
        let _ = fs::remove_file(&index);
        let indexed = |args: &[&str]| {
            let out = git_command()
                .env("GIT_INDEX_FILE", &index)
                .arg("-C")
                .arg(&self.repo.path)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        if let Some(base) = base {
            indexed(&["read-tree", base]);
        }
        for (path, blob) in files {
            indexed(&[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("100644,{blob},{path}"),
            ]);
        }
        indexed(&["write-tree"])
    }
}

/// The repository the recorder's remote holds, for a test that reads it
/// as sluice's own.
pub fn remote_file(remote: &Path, reference: &str, path: &str) -> Vec<u8> {
    let out = git_command()
        .arg("--git-dir")
        .arg(remote)
        .args(["show", &format!("{reference}:{path}")])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    out.stdout
}
