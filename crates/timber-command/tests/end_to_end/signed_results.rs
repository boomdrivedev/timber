//! A release made from the signed result that its landing names, by the
//! built binary alone: a run's folder, one archive named by its build's
//! identity and the run's `signed-result.json`, is pushed into a layout; a
//! landing commit names the result in its `Sluice-Signed-Result` line; and
//! a fresh clone, with no record of a run anywhere and no program but git
//! and the shell of its notes' template on its `PATH`, publishes the
//! archive's bytes, though a command of that template writes into the
//! archive's file once it is restored. The result is signed as
//! sluice signs a pool's run, an envelope whose signature carries the job's
//! certificate and the log's entry, by a key that a stand-in instance
//! certifies for the workflow that the policy names. A landing whose result the layout no
//! longer holds is refused with the command that makes it again. A prune
//! keeps what a landing names, and is refused in a shallow clone. Needs git
//! and ssh-keygen, so it is in the tools layer.

use crate::keyless::StandIn;
use crate::scratch;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use scratch::recorder::{Ran, Recorder};
use scratch::{build_outputs, git_command, named_origin, Repo, Scratch, HOME_ENV, POLICY_FILE};
use serde_json::Value;
use timber_command::profiles::store::layout::Layout;
use timber_seams::{result_name, BuildId, Digest, Held, Name, Store};

pub const CHECK: &str = "site:make";
pub const SYSTEM: &str = "linux-x64";

/// What the check wrote on the run's machine, and no other machine holds.
pub const WROTE: &[u8] = b"the site that the run made";

/// The identity of the build that the run answers for, as moon names one.
pub const BUILD: &str = "b7e1c0ffee00000000000000000000000000000000000000000000000000c0de";

/// A template of a version's notes, whose command writes into the file that
/// the run made, in each checkout of a revision that a publish keeps, and
/// prints the notes as it was given them.
const TEMPLATE: &str = r#"[changelog]
body = "{{ version }}"
postprocessors = [{ pattern = ".", replace_command = """
for file in .git/timber/builds/*/site/dist/site.txt; do
  printf 'the notes' > "$file"
  printf 'ran' > .git/template-ran
done
while IFS= read -r line || [ -n "$line" ]; do printf '%s\\n' "$line"; done
""" }]
"#;

/// The built binary in `repo` as a host whose folders lie under `home` and
/// whose `PATH` is `path`.
fn timber(home: &Path, path: &Path, repo: &Repo, args: &[&str]) -> Output {
    let mut command = Command::new(crate::program::timber());
    command.args(args).current_dir(&repo.path).env_clear();
    // git as the scratch repositories are made: none of the host's
    // configuration, a fixed author.
    for (name, value) in git_command().get_envs() {
        if let Some(value) = value {
            command.env(name, value);
        }
    }
    for (name, dir) in HOME_ENV {
        command.env(name, home.join(dir));
    }
    command.env("PATH", path).output().expect("the binary runs")
}

/// `text` as the bindings file of the host at `home`.
fn bind(home: &Path, text: &str) {
    let (_, config) = HOME_ENV
        .iter()
        .find(|(name, _)| *name == "XDG_CONFIG_HOME")
        .unwrap();
    let file = home.join(config).join("timber/config.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

/// The archive that moon keeps of the build: the one file that it wrote.
pub fn archive() -> Vec<u8> {
    let gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut tar = tar::Builder::new(gzip);
    let mut header = tar::Header::new_gnu();
    header.set_size(WROTE.len() as u64);
    header.set_mode(0o644);
    tar.append_data(&mut header, "site/dist/site.txt", WROTE)
        .unwrap();
    tar.into_inner().unwrap().finish().unwrap()
}

fn printed(out: &Output) -> String {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).to_string();
    text(&out.stdout) + &text(&out.stderr)
}

/// `name`'s entry taken out of the layout at `root`, as a registry whose
/// own rules removed the tag leaves it.
fn unname(root: &Path, name: &str) {
    let file: PathBuf = root.join("index.json");
    let mut index: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let entries = index["manifests"].as_array_mut().unwrap();
    let held = entries.len();
    entries.retain(|e| e["annotations"]["org.opencontainers.image.ref.name"] != name);
    assert_eq!(entries.len(), held - 1, "{name} has one entry");
    fs::write(&file, serde_json::to_vec(&index).unwrap()).unwrap();
}

#[test]
fn a_pushed_folder_is_published_by_the_result_its_landing_names() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    scratch.named("acme/site");
    let recorder = Recorder::new(repo, true, &scratch.path().join("keys"));
    let pool = StandIn::start();
    let outputs = build_outputs(&[("site", CHECK)]);
    repo.write(
        POLICY_FILE,
        &format!(
            "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n{outputs}\n\
             [signers.pool]\nworkflow = \"{}\"\nkinds = [\"verdict\"]\nchecks = [\"{CHECK}\"]\n",
            pool.identity()
        ),
    );
    repo.write("cliff.toml", TEMPLATE);
    repo.commit("feat: the site");
    repo.push();
    let path = scratch.path_of("git-and-sh", &["git", "sh"]);
    let layout = scratch.path().join("layouts/shared");
    let store = format!("[store]\nlayout = {:?}\n", layout.display().to_string());

    // The run's folder, pushed by its machine.
    let archive = archive();
    let made = Digest::of(&archive);
    let ran = Ran::made(CHECK, BUILD, &made);
    let run = pool.signs(&recorder.statement("c0ffee", SYSTEM, &[ran]), "pool");
    let folder = scratch.path().join("run");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{BUILD}.tar.gz")), &archive).unwrap();
    fs::write(folder.join("signed-result.json"), &run).unwrap();
    let machine = scratch.path().join("machine");
    bind(&machine, &store);
    let pushed = timber(&machine, &path, repo, &["push", folder.to_str().unwrap()]);
    assert_eq!(pushed.status.code(), Some(0), "{}", printed(&pushed));

    // The landing names it, and nothing else tells of the run.
    let line = format!("{CHECK}@{SYSTEM} {}", Digest::of(&run));
    let landed = recorder.land_with(&[&line]);
    assert_eq!(repo.git(&["ls-remote", "origin", "refs/sluice/*"]), "");

    let clone = scratch.clone_as("publisher");
    named_origin(&clone, &scratch.remote, "acme/site");
    let host = scratch.path().join("publisher-host");
    let (key, _) = recorder.key("publisher");
    bind(
        &host,
        &format!(
            "{store}\n[landing]\nsluice = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"publisher\"\nkey = {:?}\n\n\
             [sigstore]\nroot = {:?}\nsigning = {:?}\n",
            key.display().to_string(),
            pool.root.display().to_string(),
            pool.signing.display().to_string()
        ),
    );
    let published = timber(&host, &path, &clone, &["publish", &landed, "--json"]);
    assert_eq!(published.status.code(), Some(0), "{}", printed(&published));
    let answer: Value = serde_json::from_slice(&published.stdout).unwrap();
    let artifact = &answer["value"]["components"][0]["value"]["artifacts"][0];
    assert_eq!(artifact["output"], "site", "{answer}");
    let bytes = Digest::parse(artifact["bytes"].as_str().unwrap()).unwrap();
    let held = Layout::open(&layout).unwrap().read(&bytes);
    assert_eq!(held, Ok(Held::Bytes(WROTE.to_vec())));
    assert!(clone.path.join(".git/template-ran").is_file());

    // An entry before the last of its push is refused naming the last, and
    // the last is not held to a line of a check that it does not take.
    let entry = recorder.land_with(&["later-entry"]);
    let last = recorder.land_with(&[&line, "web:docs@linux-x64 sha256:c0ffee"]);
    clone.git(&["pull", "-q"]);
    let refused = timber(&host, &path, &clone, &["publish", &entry]);
    let told = printed(&refused);
    assert_eq!(refused.status.code(), Some(1), "{told}");
    let holds = format!("a later landing of the same push holds the work of {entry}");
    assert!(told.contains(&format!("{holds}: release {last}")), "{told}");
    let published = timber(&host, &path, &clone, &["publish", &last]);
    assert_eq!(published.status.code(), Some(0), "{}", printed(&published));

    // The result gone, another landing by it is refused.
    unname(&layout, result_name(&Digest::of(&run)).as_str());
    let another = recorder.land_with(&[&line]);
    clone.git(&["pull", "-q"]);
    let refused = timber(&host, &path, &clone, &["publish", &another]);
    let printed = printed(&refused);
    assert_eq!(refused.status.code(), Some(1), "{printed}");
    let again = format!("sluice check {another} --check {CHECK} --again");
    assert!(printed.contains(&again), "{printed}");
}

/// Two runs' files and results lie in a layout since long before the keeping
/// time, and a landing names the first run's: a prune in a clone with a depth
/// of one is refused and removes nothing, and one in a whole clone leaves that
/// run's file and result alone.
#[test]
fn a_prune_keeps_what_a_landing_names_and_refuses_a_shallow_clone() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let recorder = Recorder::new(repo, true, &scratch.path().join("keys"));
    repo.write(POLICY_FILE, "outputs = [\"site\"]\n");
    repo.commit("feat: the site");
    repo.push();
    let layout = scratch.path().join("layout");
    Layout::create(&layout).unwrap();
    let store = Layout::open(&layout).unwrap().with_clock(|| 1_600_000_000);
    let named = |bytes: &[u8], name: &dyn Fn(&Digest) -> Name| {
        let digest = store.put_bytes(bytes).unwrap().digest;
        let name = name(&digest);
        store.name(&name, &digest, None).unwrap();
        (
            BuildId::new(name.as_str().strip_prefix("cache/").unwrap()),
            digest,
        )
    };
    let [kept, gone] = ["one", "another"].map(|wrote| {
        let of_build = |digest: &Digest| timber_core::cache_name_at(&BuildId::new(BUILD), digest);
        let (file, made) = named(wrote.as_bytes(), &of_build);
        let run = recorder.sign("box", "c0ffee", SYSTEM, &[Ran::made(CHECK, BUILD, &made)]);
        let (result, digest) = named(&run, &result_name);
        ([file, result], digest)
    });
    recorder.land_with(&[&format!("{CHECK}@{SYSTEM} {}", kept.1)]);
    let listed = || {
        let entries = Layout::open(&layout).unwrap().cache_entries().unwrap();
        let mut builds: Vec<BuildId> = entries.into_iter().map(|(build, _)| build).collect();
        builds.sort();
        builds
    };
    let sorted = |mut builds: Vec<BuildId>| {
        builds.sort();
        builds
    };

    let path = scratch.path_of("git-alone", &["git"]);
    let host = scratch.path().join("host");
    bind(
        &host,
        &format!(
            "[store]\nlayout = {:?}\n\n[landing]\nsluice = {{ remote = \"origin\" }}\n",
            layout.display().to_string()
        ),
    );
    let shallow = scratch.clone_with("shallow", &["--depth=1"]);
    let refused = timber(&host, &path, &shallow, &["prune"]);
    let words = printed(&refused);
    assert_eq!(refused.status.code(), Some(1), "{words}");
    assert!(words.contains("the clone is shallow"), "{words}");
    assert!(words.contains("--unshallow"), "{words}");
    let every = [kept.0.clone(), gone.0].concat();
    assert_eq!(listed(), sorted(every));

    let whole = scratch.clone_with("whole", &[]);
    let pruned = timber(&host, &path, &whole, &["prune"]);
    assert_eq!(pruned.status.code(), Some(0), "{}", printed(&pruned));
    assert_eq!(listed(), sorted(kept.0.to_vec()), "{}", printed(&pruned));
}
