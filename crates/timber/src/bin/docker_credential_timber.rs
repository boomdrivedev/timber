//! `docker-credential-timber`, the credential helper timber ships for the
//! cloud's own registry (docker-credential-timber-signs-in-to-the-clouds-registry):
//! a Docker configuration whose `credHelpers` names `timber` for a
//! registry's host runs it with a verb of Docker's credential helper
//! protocol. The name of its build, which this package's build script
//! gives, and the GitHub Actions job it runs in are handed to the library,
//! which makes every answer. A commit compiles this package again, so it
//! holds nothing else
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use timber_command::profiles::drive_store::drive::job::JobSync;
use timber_command::profiles::store::registry::helper;

fn main() {
    helper::main(
        timber_command::Build {
            tree: env!("TIMBER_TREE"),
            built_by: env!("TIMBER_BUILD"),
        },
        JobSync::process(),
    )
}
