use std::io::Write;

use clap::Parser;
use timber::bindings::{self, For};
use timber::{run, Cli, Command};
use timber_seams::{Seam, SeamError, Source};

/// The command line over the host's bindings file
/// (the-host-binds-its-seams-in-one-file): publish, verify, sync, push,
/// rebuild, promote, apply, status, policy and prune are bound by it, only
/// publish and push making the layout it names, `push --left` needing no
/// `[landing]`, status and policy bound on a host with none to what they
/// ask (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-host-pushes-only-the-cache-entries-of-its-own-tasks), prune to the
/// landing, the policy and the store's cache alone
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed), and
/// apply with every target profile built beside its store; serve binds
/// nothing itself, and each request the checkout that named its
/// repository.
fn main() {
    let cli = Cli::parse();
    let at = std::env::current_dir().expect("a working directory");
    let binding = match &cli.command {
        Command::Publish(_) => bindings::load(&at, For::Publish),
        Command::Verify(_) => bindings::load(&at, For::Verify),
        Command::Sync(_) => bindings::load(&at, For::Sync),
        Command::Push(args) if args.left => bindings::load(&at, For::Left),
        Command::Push(_) => bindings::load(&at, For::Push),
        Command::Rebuild(_) => bindings::load(&at, For::Rebuild),
        Command::Promote(_) => bindings::load(&at, For::Promote),
        Command::Apply(_) => bindings::load(&at, For::Apply),
        Command::Status(_) => bindings::load(&at, For::Status),
        Command::Policy(_) => bindings::load(&at, For::Policy),
        Command::Prune(_) => bindings::load(&at, For::Prune),
        Command::Serve(_) => Err(SeamError::absent(
            &Source::new(Seam::Host, "bindings"),
            "binding, since serve binds each request's checkout itself",
        )),
    };
    let mut out = std::io::stdout().lock();
    let code = run(&cli, &binding, &at, &mut out);
    let _ = out.flush();
    std::process::exit(code);
}
