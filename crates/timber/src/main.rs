use std::io::Write;

use clap::Parser;
use timber::{credentials, run, Cli};

/// The command line over the host's bindings file
/// (the-host-binds-its-seams-in-one-file): publish, verify, sync, push,
/// rebuild, promote, apply, status, policy and prune are bound by it, only
/// publish and push making the layout it names, `push --left` needing no
/// `[landing]`, status and policy bound on a host with none to what they
/// ask (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-host-pushes-only-the-cache-entries-of-its-own-tasks), prune to the
/// landing, the policy and the store's cache alone
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed), and
/// apply with every target profile built beside its store, each drive store
/// the store of the drive the command names; serve binds nothing itself,
/// and each request the checkout that named its repository; check binds
/// nothing, reading the checkout's policy alone; and verify of
/// a drive's export binds nothing, checking it under the trusted root it
/// is given alone.
///
/// Three things come before the command line is read, while this process
/// has one thread and has run no program: the helper that holds a
/// credential's file in memory for another timber, where this process is
/// one; the read of an apply's credentials, where it is that one; and, in
/// a job, each sign-in of the installation's place taken out of this
/// process's variables (timber-keeps-no-credential).
fn main() {
    if let Some(code) = file_lease::maybe_run_helper().or_else(credentials::reader::maybe_read) {
        std::process::exit(code);
    }
    credentials::job::take_sign_ins();
    let cli = Cli::parse();
    let at = std::env::current_dir().expect("a working directory");
    let binding = cli.command.binding(&at);
    let mut out = std::io::stdout().lock();
    let code = run(&cli, &binding, &at, &mut out);
    let _ = out.flush();
    std::process::exit(code);
}
