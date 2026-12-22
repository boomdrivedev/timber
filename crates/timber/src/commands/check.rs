//! `timber check`: the `.config/timber.toml` of the checkout read before a
//! merge, and each part of it refused that an apply would refuse, by the
//! one reading that apply runs at the landed head
//! ([`timber_core::reading`]). A gate runs it from a task that the
//! repository writes, with a timber that the repository pins
//! (a-plugins-check-is-a-program-that-its-project-pins-and-runs).
//!
//! It reads the working tree that holds the folder it runs in, committed
//! or not, and nothing else: no bindings file, no key, no credential, no
//! store and no network, and it runs no program. So it is bound to
//! nothing, and governs nothing: a publish, a move and an apply read the
//! policy at a landed revision
//! (the-policy-is-read-from-a-landed-revision). The targets that read each
//! installation's settings are the repository's definitions and timber's
//! own adapters, bound over no store; an adapter that only a host defines
//! is absent, since a check that a gate requires fails what it cannot
//! judge (a-gate-check-fails-what-it-cannot-read).

// The rules that read it are judged in a later commit.
#[allow(dead_code)]
mod gates;
#[allow(dead_code)]
mod release;
#[allow(dead_code)]
mod workflows;

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{answer_json, reading, History, ReadInstallation, Targets};
use timber_seams::{ComponentName, InstallationName, Seam, SeamError, SeamResult, TargetProfile};

use crate::profiles::policy::file::{PolicyFile, POLICY_FILE};
use crate::{bindings, render};

#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// An installation of a policy that reads: its component where it is
/// one's, its name, and the adapter its target names, none where it names
/// no target and nothing applies it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckedInstallation {
    pub component: Option<ComponentName>,
    pub installation: InstallationName,
    pub adapter: Option<TargetProfile>,
}

impl CheckedInstallation {
    fn of(read: ReadInstallation<'_>) -> CheckedInstallation {
        CheckedInstallation {
            component: read.declared.channel.component,
            installation: read.declared.name,
            adapter: read.declared.target.map(|table| table.profile),
        }
    }
}

/// Each installation of the policy, or every part of it refused.
type Checked = Result<Vec<CheckedInstallation>, Vec<SeamError>>;

/// `timber check` in the folder `at`: exit 0 where the policy reads, and
/// otherwise the exit of the worst of its refusals.
pub fn run(args: &CheckArgs, at: &Path, out: &mut dyn Write) -> i32 {
    let checked = check(at);
    let _ = if args.json {
        render::document(out, &document(&checked))
    } else {
        text(out, &checked)
    };
    match &checked {
        Ok(_) => render::OK,
        Err(refused) => render::worst(refused.iter().map(render::code)),
    }
}

fn check(at: &Path) -> Checked {
    let one = |not: SeamError| vec![not];
    let root = History::working_tree_of(at).map_err(one)?;
    let stated = PolicyFile::new(&root).stated_in(&root).map_err(one)?;
    let (bound, adapters) = bindings::targets_over_nothing(&root).map_err(one)?;
    let targets = Targets {
        bound: &bound,
        adapters: &adapters,
    };
    let read = reading(stated, targets, None)?;
    Ok(read
        .installations
        .into_iter()
        .map(CheckedInstallation::of)
        .collect())
}

/// `not` in one refusal's words, which follow the policy file's name: what
/// the reader said of the file; for a target, what could not be read and
/// what its adapter said; and for a part that is not there, what lacks it.
fn words(not: &SeamError) -> String {
    match not {
        SeamError::Unreadable(u) => match &u.said {
            Some(said) if u.source.seam == Seam::Policy && u.what == POLICY_FILE => said.clone(),
            Some(said) => format!("{}: {said}", u.what),
            None => not.to_string(),
        },
        SeamError::Absent(_) | SeamError::Refused(_) => not.to_string(),
    }
}

/// Each refusal, the file and why; or, of a policy that reads, each
/// installation with its adapter.
fn text(out: &mut dyn Write, checked: &Checked) -> io::Result<()> {
    match checked {
        Err(refused) => {
            for not in refused {
                writeln!(out, "{POLICY_FILE}: {}", words(not).trim_end())?;
            }
        }
        Ok(installations) => {
            writeln!(out, "{POLICY_FILE} reads, and nothing in it is refused")?;
            for checked in installations {
                let named = match &checked.component {
                    Some(component) => format!("{} of {component}", checked.installation),
                    None => checked.installation.to_string(),
                };
                match &checked.adapter {
                    Some(adapter) => writeln!(out, "  {named}: {adapter}")?,
                    None => writeln!(out, "  {named}: no target, and nothing applies it")?,
                }
            }
        }
    }
    Ok(())
}

/// The answer as one document: `refusals`, each in the one form every
/// command prints an answer that is not one, and `installations`, those of
/// a policy that reads.
fn document(checked: &Checked) -> Value {
    let (installations, refused): (&[CheckedInstallation], &[SeamError]) = match checked {
        Ok(installations) => (installations, &[]),
        Err(refused) => (&[], refused),
    };
    let refusals: Vec<Value> = refused
        .iter()
        .map(|not| answer_json(&SeamResult::<()>::Err(not.clone())))
        .collect();
    json!({ "refusals": refusals, "installations": installations })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use clap::Parser;
    use tempfile::TempDir;
    use timber_fakes::Fakes;
    use timber_seams::{Branch, Revision, SignerId, Source};

    use super::*;
    use crate::{Binding, Cli};

    /// A scratch repository, its policy file written and committed on
    /// `main`.
    struct Scratch {
        dir: TempDir,
        head: Revision,
    }

    /// One component `web`, which declares what every policy here does.
    const WEB: &str = "[[component]]\nname = \"web\"\noutputs = [\"site\"]\npaths = [\"site/**\"]\nprefix = \"web-v\"\n\n";

    impl Scratch {
        /// `policy` after [`WEB`], committed.
        fn of(policy: &str) -> Scratch {
            let dir = TempDir::new().unwrap();
            let mut init = git2::RepositoryInitOptions::new();
            init.initial_head("main");
            let repo = git2::Repository::init_opts(dir.path(), &init).unwrap();
            write(dir.path(), &format!("{WEB}{policy}"));
            let mut index = repo.index().unwrap();
            index.add_path(Path::new(POLICY_FILE)).unwrap();
            let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
            let author = git2::Signature::now("timber", "timber@example.com").unwrap();
            let head = repo
                .commit(Some("HEAD"), &author, &author, "feat: web\n", &tree, &[])
                .unwrap();
            Scratch {
                head: Revision::new(head.to_string()),
                dir,
            }
        }

        fn at(&self) -> PathBuf {
            self.dir.path().to_path_buf()
        }

        fn check(&self) -> (i32, String) {
            check_in(&self.at(), &["check"])
        }

        /// The refusals of the check as its document holds them.
        fn refusals(&self) -> Vec<Value> {
            let (code, printed) = check_in(&self.at(), &["check", "--json"]);
            assert_ne!(code, render::OK, "{printed}");
            let printed: Value = serde_json::from_str(&printed).unwrap();
            printed["refusals"].as_array().unwrap().clone()
        }
    }

    fn write(root: &Path, text: &str) {
        fs::create_dir_all(root.join(".config")).unwrap();
        fs::write(root.join(POLICY_FILE), text).unwrap();
    }

    /// `args` as the command line runs them in `at`, over the binding the
    /// command makes itself: none.
    fn check_in(at: &Path, args: &[&str]) -> (i32, String) {
        let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .expect("the arguments parse");
        let binding = cli.command.binding(at);
        assert!(binding.is_err(), "timber check bound something");
        let mut out = Vec::new();
        let code = crate::run(&cli, &binding, at, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// The installation `live` of `web` on stable, with the lines `more`.
    fn live(more: &str) -> String {
        format!("[installations.web.live]\nchannel = \"stable\"\n{more}\n")
    }

    const JENKINS: &str = "runs = { ci = \"jenkins\" }";

    // Requirement: timber check reads the checkout's policy alone

    #[test]
    fn an_edit_not_yet_committed_is_what_is_read_from_any_folder_of_the_tree() {
        let s = Scratch::of(&live(""));
        assert_eq!(s.check().0, render::OK);
        write(
            &s.at(),
            &format!("{WEB}[installations.web.live]\nwaits = false\n"),
        );
        let within = s.at().join("site/pages");
        fs::create_dir_all(&within).unwrap();
        for at in [s.at(), within] {
            let (code, printed) = check_in(&at, &["check"]);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains("[installations.web.live]"), "{printed}");
        }
    }

    #[test]
    fn a_checkout_with_no_policy_is_absent_naming_the_file() {
        let s = Scratch::of("");
        fs::remove_file(s.at().join(POLICY_FILE)).unwrap();
        let (code, printed) = s.check();
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(
            printed.contains("holds no .config/timber.toml"),
            "{printed}"
        );
    }

    #[test]
    fn a_folder_of_no_repository_is_unreadable_naming_it() {
        let dir = TempDir::new().unwrap();
        let (code, printed) = check_in(dir.path(), &["check"]);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.contains(&dir.path().display().to_string()),
            "{printed}"
        );
    }

    // Requirement: timber check refuses each part of a policy that an
    // apply reads

    #[test]
    fn a_bad_installation_is_refused_on_a_line_that_names_it() {
        let (code, printed) = Scratch::of(&live(JENKINS)).check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.starts_with(".config/timber.toml: [installations.web.live]"),
            "{printed}"
        );
        assert!(printed.contains("runs.ci"), "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
    }

    #[test]
    fn the_table_of_the_older_form_is_refused_naming_the_one_to_write() {
        let older = "[environments.web.live]\nchannel = \"stable\"\n"; // boom: allow environment
        let (code, printed) = Scratch::of(older).check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        for named in [
            "[environments.web.live]", // boom: allow environment
            "[installations.web.live]",
        ] {
            assert!(printed.contains(named), "{printed}");
        }
    }

    #[test]
    fn a_workflow_table_that_cannot_be_read_is_refused() {
        let (code, printed) = Scratch::of("[workflow]\naction = \"v1\"\n").check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.starts_with(".config/timber.toml: [workflow]"),
            "{printed}"
        );
        assert!(printed.contains("full hash"), "{printed}");
    }

    #[test]
    fn two_parts_refused_are_two_refusals_in_text_and_in_the_document() {
        let s = Scratch::of(&format!(
            "[workflow]\naction = \"v1\"\n\n{}",
            live("target.cloudflare_workers = { floder = \"site\" }")
        ));
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(lines.len(), 2, "{printed}");
        assert!(lines[0].contains("[workflow]"), "{printed}");
        for named in ["floder", "live", "web"] {
            assert!(lines[1].contains(named), "{printed}");
        }
        let refusals = s.refusals();
        assert_eq!(refusals.len(), 2, "{refusals:?}");
        for (refusal, named) in refusals.iter().zip(["[workflow]", "floder"]) {
            assert_eq!(refusal["answer"], "unreadable", "{refusal}");
            assert!(refusal["unreadable"].to_string().contains(named));
        }
    }

    #[test]
    fn a_claim_by_a_signer_not_named_is_refused() {
        let claim = "[acceptance]\nrequire = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";
        let (code, printed) = Scratch::of(claim).check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("[acceptance]"), "{printed}");
        assert!(printed.contains("laptop"), "{printed}");
    }

    // Requirement: timber check reads each target's settings by its adapter

    #[test]
    fn the_repositorys_definition_that_cannot_be_read_is_refused() {
        let (code, printed) = Scratch::of(&format!(
            "[adapters.fly.settings]\napp = {{}}\n\n{}",
            live("target.fly = { app = \"web\" }")
        ))
        .check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("[adapters.fly]"), "{printed}");
        assert!(printed.contains("apply"), "{printed}");
    }

    #[test]
    fn the_repositorys_definition_reads_the_settings() {
        let (code, printed) = Scratch::of(&format!(
            "[adapters.fly]\napply = [[\"flyctl\", \"{{{{app}}}}\"]]\n[adapters.fly.settings]\napp = {{}}\n\n{}",
            live("target.fly = { app = \"web\" }")
        ))
        .check();
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains("live of web: fly"), "{printed}");
    }

    #[test]
    fn an_adapter_that_only_a_host_defines_is_absent() {
        let (code, printed) = Scratch::of(&live("target.fly = { app = \"web\" }")).check();
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(printed.contains("holds no target profile fly"), "{printed}");
    }

    // Requirement: timber check refuses an installation that is applied
    // and names no target

    #[test]
    fn runs_with_no_target_is_absent_and_neither_passes() {
        let (code, printed) = Scratch::of(&live("runs = { ci = \"github-actions\" }")).check();
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(
            printed.contains("target of installation live of web"),
            "{printed}"
        );
        let (code, printed) =
            Scratch::of("[installations.web.staging]\nchannel = \"beta\"\n").check();
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains("staging of web: no target"), "{printed}");
    }

    // Requirement: Each refusal of timber check is one the reader can act
    // on

    #[test]
    fn a_policy_that_reads_names_each_installation_and_its_adapter() {
        let s = Scratch::of(&live("target.cloudflare_workers = { folder = \"site\" }"));
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(
            printed,
            ".config/timber.toml reads, and nothing in it is refused\n  \
             live of web: cloudflare_workers\n"
        );
        let (code, printed) = check_in(&s.at(), &["check", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            printed,
            json!({
                "refusals": [],
                "installations": [{
                    "component": "web",
                    "installation": "live",
                    "adapter": "cloudflare_workers",
                }],
            })
        );
    }

    #[test]
    fn the_exit_is_the_worst_refusals() {
        let s = Scratch::of(&format!(
            "[workflow]\naction = \"v1\"\n\n{}",
            live("target.fly = { app = \"web\" }")
        ));
        assert_eq!(s.refusals()[1]["answer"], "absent");
        assert_eq!(s.check().0, render::UNREADABLE);
    }

    // Requirement: Apply reads the whole policy first, as timber check does

    /// The policy committed and landed, read in its checkout and by an
    /// apply of `live` over the real policy file, git answered in the
    /// process: one refusal in the same words, and nothing else asked.
    #[test]
    fn apply_refuses_the_same_policy_in_the_same_words() {
        let s = Scratch::of(&live(&format!("{JENKINS}\ntarget.fake = {{}}")));
        let checked = s.refusals();
        assert_eq!(checked.len(), 1, "{checked:?}");

        let mut fakes = Fakes::new();
        fakes.landing.land(&Branch::new("main"), &s.head);
        let target = fakes.target(&TargetProfile::new("fake"));
        let mut seams = fakes.seams();
        seams.policy = Box::new(PolicyFile::new(s.at()));
        let binding = Ok(Binding {
            drive: crate::profiles::drive_store::drive::open::local(),
            seams,
            store: Source::new(Seam::Store, "layout /srv/timber/layout"),
            signer: Some(SignerId::new("host")),
            trust: vec![],
            upstreams: Default::default(),
            shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
        });
        let args = ["timber", "apply", "live", "--component", "web", "--json"];
        let cli = Cli::try_parse_from(args).unwrap();
        let _git = crate::profiles::landing::checkout::git();
        let mut out = Vec::new();
        let code = crate::run(&cli, &binding, &s.at(), &mut out);
        assert_eq!(code, render::UNREADABLE);
        let applied: Value = serde_json::from_slice(&out).unwrap();

        let said = |answer: &Value| answer["unreadable"]["said"].as_str().unwrap().to_string();
        assert_eq!(said(&applied), said(&checked[0]));
        assert!(said(&applied).contains("[installations.web.live]"));
        assert_eq!(fakes.drive_store.calls().len(), 0, "the drive store");
        assert_eq!(fakes.store.calls().len(), 0, "the store");
        assert_eq!(fakes.signer.calls().len(), 0, "the signer");
        assert_eq!(target.calls().len(), 0, "the target");
    }
}
