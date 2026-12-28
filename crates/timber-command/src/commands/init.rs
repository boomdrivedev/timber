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
