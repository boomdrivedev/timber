//! `timber init`: with no command, the host's local trust domain made or
//! answered ([`domain`]); `timber init actions`, the workflow timber
//! writes ([`actions`]). The first binds the trust domain's ledger itself
//! and reads no repository
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign);
//! the second is bound to the landing, the policy and the targets
//! (every-merge-and-each-deploy-runs-one-timber-workflow).

pub mod actions;
pub mod domain;

use std::io::Write;
use std::path::Path;

use clap::{Args, Subcommand};
use timber_seams::SeamResult;

use crate::Binding;

#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct InitArgs {
    #[command(subcommand)]
    pub command: Option<InitCommand>,
    #[command(flatten)]
    pub domain: domain::DomainArgs,
}

#[derive(Debug, Subcommand)]
pub enum InitCommand {
    /// Write `.github/workflows/timber.yml` from the policy at the
    /// branch's landed head: one job whose one step is timber's action.
    Actions(actions::ActionsArgs),
}

/// `timber init [<command>]`: the command over `binding` in the repository
/// at `at`, or, with none, the local trust domain over its own ledger.
pub fn run(args: &InitArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    match &args.command {
        Some(InitCommand::Actions(args)) => actions::run(args, binding, at, out),
        None => domain::run(&args.domain, out),
    }
}
