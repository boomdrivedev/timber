//! `timber init`: with no command, each installation of the policy at the
//! branch's landed head set up ([`setup`]), or, given the owner's key with
//! `--key`, the host's local trust domain made or answered ([`domain`]);
//! `timber init actions`, the workflow timber writes ([`actions`]). The
//! setup and the workflow are bound to the landing, the policy and the
//! targets (timbers-setup-makes-each-installations-github-environment, <!-- boom: allow environment -->
//! every-merge-and-each-deploy-runs-one-timber-workflow). The trust domain
//! reads no repository, and binds its ledger itself
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign).

pub mod actions;
pub mod domain;
pub(in crate::commands) mod setup;

use std::io::Write;
use std::path::Path;

use clap::{Args, Subcommand};
use timber_seams::SeamResult;

use crate::Binding;
pub use setup::SetupArgs;

#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct InitArgs {
    #[command(subcommand)]
    pub command: Option<InitCommand>,
    #[command(flatten)]
    pub domain: domain::DomainArgs,
    #[command(flatten)]
    pub setup: SetupArgs,
}

#[derive(Debug, Subcommand)]
pub enum InitCommand {
    /// Write `.github/workflows/timber.yml` from the policy in this
    /// checkout, committed or not: one job whose one step is timber's action.
    Actions(actions::ActionsArgs),
}

impl InitArgs {
    /// Whether the command makes or answers the host's trust domain: it
    /// names a key of the owner's, and no command.
    pub fn makes_domain(&self) -> bool {
        self.command.is_none() && self.domain.names_a_key()
    }

    /// Whether the command asks hidden questions, which the setup alone
    /// does, and only of a person at the terminal.
    pub fn asks_hidden(&self) -> bool {
        self.command.is_none() && !self.makes_domain() && self.setup.asks()
    }

    /// The drive the setup names on GitHub; the workflow's write and the
    /// trust domain take none.
    pub fn drive(&self) -> Option<&str> {
        self.setup.drive.as_deref()
    }
}

/// `timber init [<command>]`: the command over `binding` in the repository
/// at `at`; with none, the trust domain over its own ledger where a key is
/// named, and else the setup.
pub fn run(args: &InitArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    match &args.command {
        Some(InitCommand::Actions(args)) => actions::run(args, binding, at, out),
        None if args.makes_domain() => domain::run(&args.domain, args.setup.json, out),
        None => setup::run(&args.setup, binding, at, out),
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use crate::profiles::run::stand_in::at_terminal;
    use crate::{Cli, Command};

    fn asks_hidden(args: &[&str]) -> bool {
        let cli = Cli::try_parse_from([&["timber", "init"], args].concat()).unwrap();
        let Command::Init(init) = cli.command else {
            panic!("{args:?} is not init");
        };
        init.asks_hidden()
    }

    #[test]
    fn the_setup_alone_asks_hidden_questions_and_only_at_a_terminal() {
        assert!(!asks_hidden(&[]));
        at_terminal(|| {
            assert!(asks_hidden(&[]));
            assert!(!asks_hidden(&["--json"]));
            assert!(!asks_hidden(&["--sign-in-stdin", "site/live"]));
            assert!(!asks_hidden(&["--key", "id_ed25519_sk"]));
            assert!(!asks_hidden(&["actions"]));
        });
    }
}
