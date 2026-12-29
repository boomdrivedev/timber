//! sluice itself, gating a scratch repository's `main`: the branch's
//! policy requires moon tasks and trusts the signer `box`, the host
//! signs as `box`, and a submission is landed by `sluice submit` and
//! `sluice step`, as a host lands one, each run that made files ended by
//! the push that a test gives it
//! (a-run-ends-with-the-push-of-its-cache-entries). sluice runs with a home, a
//! configuration, a state and a cache of its own in the scratch
//! directory, and none of the `SLUICE_*` or `MOON_*` variables of a gate
//! that may be running these tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use timber_seams::Digest;

use super::recorder::Recorder;
use super::{git_command, sluice, Repo, Scratch, MAIN};

/// The signer the gate signs as.
pub const SIGNER: &str = "box";

/// sluice gating a scratch repository.
pub struct Gate {
    repo: Repo,
    home: PathBuf,
    sessions: PathBuf,
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

impl Gate {
    /// sluice over `scratch`'s repository, whose `main` on `origin`
    /// requires `required` and trusts `box`, committed and pushed; the
    /// host's configuration names `box` and the key `recorder` keeps for
    /// it. sluice runs `push` by `sh -c` at the end of each run that made
    /// files, `{folder}` in it the folder of those files and of the run's
    /// signed result. The repository's moon workspace is the caller's.
    pub fn new(scratch: &Scratch, recorder: &Recorder, required: &[&str], push: &str) -> Gate {
        let home = scratch.path().join("sluice-home");
        for dir in ["home", "config/sluice", "state", "cache", "data"] {
            fs::create_dir_all(home.join(dir)).unwrap();
        }
        let (key, _) = recorder.key(SIGNER);
        fs::write(
            home.join("config/sluice/config.toml"),
            format!(
                "[signing]\nsigner = \"{SIGNER}\"\nkey = {:?}\n\n[peers]\nname = \"box-host\"\n",
                key.display().to_string()
            ),
        )
        .unwrap();
        let required: Vec<String> = required.iter().map(|r| format!("\"{r}\"")).collect();
        let push = toml::Value::String(push.into());
        let repo = scratch.repo.clone();
        repo.write(
            ".config/sluice.toml",
            &format!(
                "[tests]\nrunner = \"moon\"\n\n\
                 [cache]\npush = {push}\n\n\
                 [signers.{SIGNER}]\nssh = \"{SIGNER} {}\"\n\n\
                 [branches.main]\nrequired = [{}]\ntimeout = \"5m\"\nremote = \"origin\"\ntrust = [\"{SIGNER}\"]\n",
                recorder.public_key(SIGNER),
                required.join(", ")
            ),
        );
        repo.commit("chore: sluice gates main");
        repo.push();
        let sessions = scratch.path().join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        Gate {
            repo,
            home,
            sessions,
        }
    }

    /// sluice in `dir`, as the scratch host runs it: with none of the
    /// `HERDR_*` variables of the session running these tests, through
    /// which sluice would tell that session's pane of the scratch landings.
    fn sluice(&self, dir: &Path, args: &[&str]) -> Output {
        let mut command = Command::new(sluice());
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy().to_string();
            if name.starts_with("SLUICE_")
                || name.starts_with("MOON_")
                || name.starts_with("HERDR_")
            {
                command.env_remove(&name);
            }
        }
        // git as the scratch repositories are made: none of the host's
        // configuration, a fixed author; the home is sluice's own.
        let git = git_command();
        for (name, value) in git.get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        command
            .args(args)
            .current_dir(dir)
            .env("HOME", self.home.join("home"))
            .env("XDG_CONFIG_HOME", self.home.join("config"))
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_DATA_HOME", self.home.join("data"))
            .stdin(Stdio::null());
        command.output().expect("sluice runs")
    }

    /// A session's unit off `main` writing `files`, submitted to `main`
    /// and stepped until sluice landed it; answers the landing commit,
    /// `main`'s head on the remote.
    pub fn land(&self, name: &str, files: &[(&str, &str)]) -> String {
        self.submit(&self.unit(name, files))
    }

    /// A session's unit off `main` writing `files`, committed and not yet
    /// submitted.
    fn unit(&self, name: &str, files: &[(&str, &str)]) -> Repo {
        let dir = self.sessions.join(name);
        self.repo.git(&["fetch", "-q", "origin"]);
        self.repo.git(&[
            "worktree",
            "add",
            "-q",
            "-b",
            &format!("unit/{name}"),
            dir.to_str().unwrap(),
            "origin/main",
        ]);
        let unit = Repo { path: dir.clone() };
        for (file, contents) in files {
            unit.write(file, contents);
        }
        unit.commit(&format!("feat: {name}"));
        unit
    }

    /// `unit` submitted to `main` and stepped until sluice landed it;
    /// answers the landing commit, `main`'s head on the remote.
    fn submit(&self, unit: &Repo) -> String {
        let out = self.sluice(&unit.path, &["submit", MAIN, "--no-wait", "--json"]);
        assert!(out.status.success(), "{}", text(&out));
        let submitted: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let id = submitted["id"].as_u64().unwrap().to_string();
        let deadline = Instant::now() + Duration::from_secs(180);
        loop {
            let out = self.sluice(&self.repo.path, &["step", MAIN, "--json"]);
            assert!(out.status.success(), "{}", text(&out));
            let out = self.sluice(&self.repo.path, &["status", &id, "--json"]);
            assert!(out.status.success(), "{}", text(&out));
            let status: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            match status["state"].as_str() {
                Some("landed") => break,
                Some("failed" | "conflict" | "withdrawn") => {
                    panic!("sluice did not land the submission: {status}")
                }
                _ => {}
            }
            assert!(Instant::now() < deadline, "sluice never landed: {status}");
            std::thread::sleep(Duration::from_millis(200));
        }
        self.repo.git(&["fetch", "-q", "origin"]);
        self.repo.git(&["merge", "-q", "--ff-only", "origin/main"]);
        self.repo.git(&["rev-parse", "origin/main"])
    }
}

/// The push that `.config/sluice.toml` names on a host, `timber push
/// {folder}` of the built binary, with each of `env` set, as the host's
/// home and configuration directory.
pub fn run_push(env: &[(&str, &Path)]) -> String {
    let quoted = |path: &Path| format!("'{}'", path.display());
    let env: Vec<String> = env
        .iter()
        .map(|(name, value)| format!("{name}={}", quoted(value)))
        .collect();
    format!(
        "{} {} push {{folder}}",
        env.join(" "),
        quoted(&crate::program::timber())
    )
}

/// Each signed result that the landing commit `landed` names, by its check,
/// as git reads the commit's trailers.
pub fn named_results(repo: &Repo, landed: &str) -> Vec<(String, Digest)> {
    let format = "--format=%(trailers:key=Sluice-Signed-Result,valueonly)";
    repo.git(&["log", "-1", format, landed])
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let named = line.split_once(' ').and_then(|(check, digest)| {
                let (check, _system) = check.split_once('@')?;
                Some((check.to_string(), Digest::parse(digest).ok()?))
            });
            named.unwrap_or_else(|| panic!("{landed} names no signed result: {line}"))
        })
        .collect()
}
