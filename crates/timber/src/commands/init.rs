//! `timber init actions`: the workflow `.github/workflows/timber.yml`,
//! written from the policy at the branch's landed head as the core makes
//! it, and a file already there read against it.

// The command that reads with it is written by the next task of the
// change; until then the reading has no caller.
#[allow(dead_code)]
mod own_step;
