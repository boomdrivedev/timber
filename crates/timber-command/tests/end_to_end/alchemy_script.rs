//! timber's own `alchemy` definition, its runs run whole with the real bun and
//! git against a stand-in Alchemy on disk: a package of the test's own that the
//! program's lockfile fixes by its path, so `bun install` puts it in place with
//! no network. The checkout holds a later version's Alchemy installed, above the
//! worktree that the deploy runs in, where bun would find it too
//! (timber-meets-each-system-through-an-adapter). Needs the shell's bun and git,
//! so it is in the tools layer.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;
use tempfile::TempDir;
use timber_command::profiles::store::layout::Layout;
use timber_command::profiles::target::adapter::{alchemy, Adapter};
use timber_command::profiles::target::{shipped, Reaching};
use timber_seams::{
    ChannelId, ChannelName, ComponentName, Given, Installation, InstallationName, RepositoryName,
    SeamError, Target,
};

use crate::nix_cache::publish_in;
use crate::scratch::{self, on_path, Repo};

/// The stand-in: a deploy keeps what it was handed, a read prints it, and each says
/// in `asked` which version of it ran.
const ALCHEMY: &str = r#"#!/usr/bin/env node
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";

const command = process.argv[2];
appendFileSync(`${at}/asked`, `${version} ${command}\n`);
if (command === "deploy") {
  const { TIMBER_INDEX: index, TIMBER_AT: at_ } = process.env;
  writeFileSync(`${at}/output`, JSON.stringify({ timber: { index, at: at_ } }));
} else {
  console.log(readFileSync(`${at}/output`, "utf8"));
}
"#;

/// The program with `package`, of `version`, in its packages and its lockfile.
fn program(checkout: &Repo, at: &Path, package: &str, version: &str) {
    let dependencies = json!({ package: format!("file:./{package}") });
    let app = json!({ "name": "app", "private": true, "dependencies": dependencies });
    checkout.write("package.json", &app.to_string());
    let of = json!({
        "name": package,
        "version": version,
        "type": "module",
        "bin": { package: "cli.js" },
    });
    checkout.write(&format!("{package}/package.json"), &of.to_string());
    let holds = format!("\nconst at = {at:?};\nconst version = {version:?};\n");
    let cli = format!("{package}/cli.js");
    checkout.write(&cli, &ALCHEMY.replacen('\n', &holds, 1));
    // Executable as committed, since bun makes a package's program so.
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(checkout.path.join(cli), mode).unwrap();
    bun(&checkout.path, &["install", "--ignore-scripts"]);
}

fn bun(at: &Path, args: &[&str]) {
    let ran = Command::new(on_path("bun"))
        .args(args)
        .current_dir(at)
        .output()
        .expect("bun starts");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{said}");
}

/// A version of the program with `package` 1.0.0 applied and reported, in a
/// checkout where a later commit has Alchemy 2.0.0, installed there: what the
/// apply answers, and a line for each run of a stand-in.
fn applied(package: &str) -> (Result<(), SeamError>, String) {
    let dir = TempDir::new().unwrap();
    let at: PathBuf = fs::canonicalize(dir.path()).unwrap();
    let checkout = Repo {
        path: at.join("checkout"),
    };
    fs::create_dir_all(&checkout.path).unwrap();
    checkout.git(&["init", "-q", "-b", scratch::MAIN]);
    checkout.write(".gitignore", "node_modules\n");
    program(&checkout, &at, package, "1.0.0");
    let revision = checkout.commit("feat: a program");
    program(&checkout, &at, "alchemy", "2.0.0");
    checkout.commit("feat: a newer Alchemy");
    assert!(checkout.path.join("node_modules/.bin/alchemy").exists());

    let store = Layout::create(at.join("layout")).unwrap();
    let mut shipped = shipped().unwrap().into_iter();
    let target = Adapter::new(
        shipped.find(|d| d.name == alchemy::NAME).unwrap(),
        &checkout.path,
        Ok(RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }),
        Reaching {
            stores: Box::new(timber_fakes::OneStore(store.clone())),
            drive_store: Box::new(timber_fakes::FakeDriveStore::new()),
            store: Box::new(store.clone()),
        },
    );
    let live = Installation {
        name: InstallationName::new("live"),
        channel: ChannelId::new(Some(ComponentName::new("app")), ChannelName::new("beta")),
        waits: false,
        // The shell's bun can be proto's, which finds its versions there.
        settings: json!({ "stage": "live", "pass_env": ["PROTO_HOME"] }),
    };
    let file = at.join("page.txt");
    fs::write(&file, "a page").unwrap();
    let bytes = b"a page".to_vec();
    let version = publish_in(&store, "app", "page.txt", &file, bytes, Some(&revision));
    let answer = target.apply(&live, &version, &Given::none());
    if answer.is_ok() {
        let running = target.report(&live, &Given::none()).unwrap();
        assert_eq!(&running.digest, version.index());
    }
    target.ended();
    let asked = fs::read_to_string(at.join("asked")).unwrap_or_default();
    (answer, asked)
}

// Requirement: The alchemy adapter runs the Alchemy that the lockfile fixes

#[test]
fn a_version_deploys_with_the_alchemy_of_its_own_lockfile() {
    let (answer, asked) = applied("alchemy");
    answer.unwrap();
    assert_eq!(asked, "1.0.0 deploy\n1.0.0 state\n");
}

#[test]
fn a_program_with_no_alchemy_in_its_packages_runs_no_other() {
    let (answer, asked) = applied("another");
    let Err(SeamError::Unreadable(not)) = answer else {
        panic!("answered {answer:?}")
    };
    let said = not.said.unwrap_or_default();
    assert!(said.contains("run bun add alchemy"), "{said}");
    assert_eq!(asked, "");
}
