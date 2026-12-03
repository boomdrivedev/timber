//! One module per command: its arguments, the one question it puts to
//! the core, and its answer as text
//! (every-surface-renders-the-one-cores-answer). A command reads the
//! asker's time from the clock and hands it to the core, which reads
//! none.

pub mod apply;
pub mod policy;
pub mod promote;
pub mod prune;
pub mod publish;
pub mod push;
pub mod rebuild;
pub mod serve;
pub mod status;
pub mod sync;
pub mod verify;

#[cfg(test)]
mod command_line;

/// The moment asked, in seconds since the Unix epoch, by this host's
/// clock.
#[cfg(not(test))]
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The moment asked in a unit test: [`MOMENT`], read from no clock
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
#[cfg(test)]
pub(crate) fn now() -> u64 {
    MOMENT
}

/// The one moment every command asks at in a unit test,
/// 2026-12-03T12:34:56Z.
#[cfg(test)]
pub(crate) const MOMENT: u64 = 1_796_301_296;

/// A stand-in for git answering the reads a binding makes of a checkout
/// before it asks any seam, each from the checkout named by `-C`, read
/// in the test's own process: whether its `HEAD` holds a file, by
/// `rev-parse --verify --quiet HEAD:<file>`, and its remotes, by `remote`
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
#[cfg(test)]
pub(crate) fn binding_git() -> crate::profiles::run::stand_in::StandIn {
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;
    StandIn::new("git", |call| {
        let args = call.args_text();
        let (Some("-C"), Some(at)) = (args.first().map(String::as_str), args.get(1)) else {
            panic!("git {} names no checkout", args.join(" "));
        };
        let repository = git2::Repository::open(at).expect("the checkout is a repository");
        let asked: Vec<&str> = args[2..].iter().map(String::as_str).collect();
        match asked[..] {
            ["rev-parse", "--verify", "--quiet", object] => {
                Ok(match repository.revparse_single(object) {
                    Ok(held) => Ran::exited(0, format!("{}\n", held.id()), ""),
                    Err(_) => Ran::exited(1, "", ""),
                })
            }
            ["remote"] => {
                let remotes = repository.remotes().expect("the remotes are listed");
                let listed: String = remotes
                    .iter()
                    .filter_map(|remote| remote.ok().flatten())
                    .map(|remote| format!("{remote}\n"))
                    .collect();
                Ok(Ran::exited(0, listed, ""))
            }
            _ => panic!("git {} is no read a binding makes", args.join(" ")),
        }
    })
}
