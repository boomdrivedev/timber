//! git where it writes a checkout's files or its index: with none of the
//! repository's hooks and no monitor of its files, and with none of timber's own
//! variables. A hook is the
//! person's, and can hand the tree that git just wrote to a program of that
//! tree, before timber has judged anything of it
//! (each-bolt-moves-an-alpha-channel-of-its-own, timber-keeps-no-credential).

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::Path;

use timber_seams::SeamResult;

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};
use crate::profiles::target::adapter::runs::DROPPED;

/// The settings that name a hook, beside the files of the hooks' folder, as git
/// runs them from 2.54: `hook.<name>.event`.
const NAMED: &str = r"^hook\..*\.event$";

/// The folder of the hooks, set to one that holds none.
const NO_FOLDER: &str = "core.hooksPath=/dev/null";

/// The program that git asks which files changed, a repository's own, turned off.
const NO_MONITOR: &str = "core.fsmonitor=false";

/// The variable that turns off each hook that a setting names. git takes a
/// setting's name whole beside a variable, where `-c` would end it at a `=`.
const OFF: &str = "TIMBER_HOOK_ENABLED";

/// `git` run in the checkout at `at` with `args`, with no hook and no monitor of the
/// files; unreadable in git's words where it exits other than zero. A filter still
/// runs, which the tree's own attributes pick among those that the person's
/// configuration names, so git and each sees of the host's variables what `git` does
/// and none of timber's.
pub(crate) fn git_with_no_hook<S: AsRef<OsStr>>(
    git: &Tool,
    at: &Path,
    args: &[S],
) -> SeamResult<Ran> {
    let mut drop = GIT_REPOSITORY_ENV.to_vec();
    drop.push(DROPPED);

    let listing = ["config", "--null", "--name-only", "--get-regexp", NAMED];
    let mut all = vec![OsStr::new("-C"), at.as_os_str()];
    all.extend(listing.map(OsStr::new));
    let listed = git.output(None, &all, &drop, &[], &[0, 1])?;

    let mut all: Vec<OsString> = vec!["-C".into(), at.into()];
    all.extend(["-c", NO_FOLDER, "-c", NO_MONITOR].map(OsString::from));
    all.extend(hooks(&listed.stdout).into_iter().map(|name| {
        let setting = [b"--config-env=hook.", name, b".enabled=", OFF.as_bytes()];
        OsString::from_vec(setting.concat())
    }));
    all.extend(args.iter().map(|arg| arg.as_ref().to_os_string()));
    let off = [(OFF, OsStr::from_bytes(b"false"))];
    git.output(None, &all, &drop, &off, &[0])
}

/// The name of each hook that `listed`, git's list of [`NAMED`], holds.
fn hooks(listed: &[u8]) -> BTreeSet<&[u8]> {
    listed
        .split(|byte| *byte == 0)
        .filter_map(|key| key.strip_prefix(b"hook.")?.strip_suffix(b".event"))
        .collect()
}

#[cfg(test)]
pub(crate) mod stand_in {
    use crate::profiles::run::Call;
    use crate::profiles::worktree::WHOLE;

    /// What a stand-in for git is asked by `call`, less what turns hooks, the monitor, a sparse checkout
    /// and the index's lock off;
    /// none where it is asked which hooks the settings name.
    pub(crate) fn asked(call: &Call) -> Option<Vec<String>> {
        let mut args = call.args_text();
        if args.last().is_some_and(|last| last == super::NAMED) {
            return None;
        }
        if args.get(3).is_some_and(|arg| arg == super::NO_FOLDER) {
            args.drain(2..6);
        }
        args.retain(|arg| !arg.starts_with("--config-env=hook.") && arg != "--no-optional-locks");
        if args.get(3).is_some_and(|arg| arg == WHOLE) {
            args.drain(2..4);
        }
        Some(args)
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{Seam, Source};

    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::under_env;

    fn runs_with(listed: &'static str, code: i32) -> Vec<(Vec<String>, Option<OsString>)> {
        let git = StandIn::new("git", move |call| {
            Ok(match stand_in::asked(call) {
                None => Ran::exited(code, listed, ""),
                Some(_) => Ran::exited(0, "", ""),
            })
        });
        let tool = Tool::new("git", Source::new(Seam::Host, "git"));
        let tool = tool.seeing(["TIMBER_SIGN_IN_TOKEN"]);
        let host = [
            ("TIMBER_SIGN_IN_TOKEN", "the job's"),
            ("AWS_PROFILE", "the person's"),
            ("LANG", "C"),
        ];
        under_env(&host, || {
            git_with_no_hook(&tool, Path::new("/work"), &["status"]).unwrap();
        });
        let calls = git.calls();
        for call in &calls {
            assert_eq!(call.var("TIMBER_SIGN_IN_TOKEN"), None);
            assert_eq!(call.var("AWS_PROFILE"), None);
            assert_eq!(call.var("LANG"), Some(OsStr::new("C")));
        }
        let run = |call: &crate::profiles::run::Call| {
            (call.args_text(), call.var(OFF).map(OsStr::to_os_string))
        };
        calls.iter().map(run).collect()
    }

    #[test]
    fn each_hook_that_a_setting_names_is_off_beside_the_hooks_folder() {
        let listed = "hook.lint.event\0hook.lint.event\0hook.a=b.c.event\0";
        let ran = runs_with(listed, 0);
        let expected = [
            "-C",
            "/work",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "--config-env=hook.a=b.c.enabled=TIMBER_HOOK_ENABLED",
            "--config-env=hook.lint.enabled=TIMBER_HOOK_ENABLED",
            "status",
        ];
        assert_eq!(ran.len(), 2);
        assert_eq!(ran[1].0, expected);
        assert_eq!(ran[1].1.as_deref(), Some(OsStr::new("false")));
    }

    #[test]
    fn a_repository_whose_settings_name_no_hook_is_no_failure() {
        let ran = runs_with("", 1);
        let expected = [
            "-C",
            "/work",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "status",
        ];
        assert_eq!(ran[1].0, expected);
    }
}
