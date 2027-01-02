//! A deploy of a scratch site for each setup that timber's action installs, by the
//! one list of them, sluice's. The built binary runs with nothing in its environment
//! but the short list that every program of an adapter sees, and with a tool folder of
//! the test's own, as a job's setup makes one; the site's own deploy then runs a tool
//! of that folder. A tool that is not found there needs a variable that the list
//! lacks. No test here signs in or reaches a network. Where the shell lacks a setup's
//! program, `tools.sh` leaves its test out by name and says so, and the test itself,
//! run by hand, fails naming it.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::own_computer::{answered, Host, DEPLOY, STUDIO};
use crate::scratch::{on_path, pinned};

/// Each setup that a test here deploys by, as its test's name begins.
const DEPLOYED_BY: [&str; 3] = ["proto", "nix", "devenv"];

/// What timber and the site's deploy run beside the tool of a setup.
const BESIDE: [&str; 5] = ["sh", "git", "mkdir", "cp", "cat"];

/// The folder `name` of `root`, made, holding a link to each of `programs`.
fn linked(root: &Path, name: &str, programs: &[(&str, PathBuf)]) -> PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap();
    for (program, at) in programs {
        symlink(at, folder.join(program)).unwrap();
    }
    folder
}

/// That a site goes out whose deploy has the shell line `ships` print `shipped`,
/// where a setup put `tools` on `PATH` and set `sets`, which `made` answers for the
/// host's scratch folder; its commit holds `files` too.
fn goes_out(
    files: &[(&str, &str)],
    ships: &str,
    made: impl FnOnce(&Path) -> (PathBuf, Vec<(&'static str, String)>),
) {
    let host = Host::new();
    host.signs_as(STUDIO);
    let (root, repo) = (host.scratch.path(), &host.scratch.repo);
    for (name, text) in files {
        repo.write(name, text);
    }
    repo.write("deploy.sh", &format!("{DEPLOY}{ships} > \"$1.by\"\n"));
    let (version, _) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");

    // timber finds its own folders by HOME alone, as in a job.
    let home = root.join("home");
    fs::create_dir_all(home.join(".local")).unwrap();
    symlink(root.join("config"), home.join(".config")).unwrap();
    symlink(root.join("state"), home.join(".local/state")).unwrap();
    let (tools, sets) = made(&root);
    let beside = linked(&root, "beside", &BESIDE.map(|name| (name, on_path(name))));
    let mut apply = Command::new(crate::program::timber());
    apply
        .args(["apply", "production", "--json"])
        .current_dir(&repo.path)
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", std::env::temp_dir())
        .env("PATH", std::env::join_paths([tools, beside]).unwrap())
        // Nothing answers there, so what asks a network fails.
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("HTTP_PROXY", "http://127.0.0.1:9")
        .envs(sets);
    let (code, json) = answered(apply);
    assert_eq!(code, Some(0), "{json}");
    let by = fs::read_to_string(host.folder.with_extension("by")).unwrap();
    assert_eq!(by.trim(), "shipped");
}

// Requirement: A run sees where a setup keeps its tools

/// A setup that joins the list has a deploy here, or this fails naming it.
#[test]
fn each_setup_that_timbers_action_installs_has_a_deploy_here() {
    let known: Vec<&str> = sluice_setup::KNOWN.iter().map(|it| it.name).collect();
    assert_eq!(known, DEPLOYED_BY);
}

/// proto starts a tool by a shim, which finds the tool and proto's own plugin for it
/// in the folder of the run's own.
#[test]
fn proto_gives_a_deploy_the_tool_of_a_folder_of_the_runs_own() {
    let (proto, shells) = (on_path("proto"), pinned("PROTO_HOME", "proto's folder"));
    let pins = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.prototools");
    let pins: toml::Table = fs::read_to_string(pins).unwrap().parse().unwrap();
    let bun = pins["bun"].as_str().unwrap();
    let pin = format!("bun = \"{bun}\"\n");
    let ships = "bun -e 'console.log(\"shipped\")'";
    goes_out(&[(".prototools", &pin)], ships, |root| {
        let own = root.join("proto");
        for folder in ["plugins", "tools/bun"] {
            fs::create_dir_all(own.join(folder)).unwrap();
        }
        let tools = linked(&own, "shims", &[("proto", proto)]);
        for file in [
            "shims/bun",
            "shims/registry.json",
            "tools/bun/manifest.json",
        ] {
            fs::copy(shells.join(file), own.join(file)).unwrap();
        }
        let version = Path::new("tools/bun").join(bun);
        symlink(shells.join(&version), own.join(&version)).unwrap();
        for plugin in fs::read_dir(shells.join("plugins")).unwrap() {
            let plugin = plugin.unwrap();
            if plugin.file_name().to_string_lossy().starts_with("bun-") {
                fs::copy(plugin.path(), own.join("plugins").join(plugin.file_name())).unwrap();
            }
        }
        let mut sets = vec![("PROTO_HOME", own.display().to_string())];
        // What the shell's own plugins were fetched under, as a tree's shell sets it.
        const FROM: &str = "PROTO_BUILTIN_REGISTRY_NAMESPACE";
        sets.extend(std::env::var(FROM).ok().map(|from| (FROM, from)));
        (tools, sets)
    });
}

/// Nix gives its tools in a profile, on `PATH`.
#[test]
fn nix_gives_a_deploy_the_nix_of_a_profile_of_the_runs_own() {
    let nix = on_path("nix");
    let ships = "nix --extra-experimental-features nix-command eval --store dummy:// \
                 --raw --expr '\"shipped\"'";
    goes_out(&[], ships, |root| {
        (linked(root, "profile/bin", &[("nix", nix)]), Vec::new())
    });
}

/// devenv gives its tools in a profile, on `PATH`: the one of the shell that this test
/// runs in, which devenv made, under a folder of the run's own.
#[test]
fn devenv_gives_a_deploy_the_tools_of_its_profile() {
    let profile = pinned("DEVENV_PROFILE", "a profile of devenv's");
    goes_out(&[], "jq -rn '\"shipped\"'", |root| {
        let own = linked(root, "devenv", &[("profile", profile)]);
        assert!(
            own.join("profile/bin/jq").exists(),
            "the profile holds no jq"
        );
        (own.join("profile/bin"), Vec::new())
    });
}
