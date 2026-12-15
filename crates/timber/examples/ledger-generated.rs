//! `cli:ledger-generated`: fails naming each file of the trust domain's
//! ledger's `events/` that is not what weir's generator writes from the
//! pinned published set's `stores/ledger/` now, and naming
//! `TIMBER_PUBLISHED_SCHEMAS` where the shell names no set
//! (each-stores-events-have-one-schema-and-one-generator,
//! each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
//! It runs no test and writes nothing, so the gate runs it.

#[path = "ledger-generated/check.rs"]
mod check;

use std::process::ExitCode;

fn main() -> ExitCode {
    let generated = check::generated();
    let found = check::schema().and_then(|schema| check::differences(&schema, &generated));
    match found {
        Ok(found) if found.is_empty() => {
            println!(
                "ledger-generated: {} is what weir writes from the published ledger schema",
                generated.display()
            );
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for difference in found {
                eprintln!("ledger-generated: {difference}");
            }
            eprintln!(
                "ledger-generated: rewrite it with `weir schema gen \"${}/stores/ledger\" --rust crates/timber/src/profiles/domain/events`",
                check::PUBLISHED
            );
            ExitCode::FAILURE
        }
        Err(why) => {
            eprintln!("ledger-generated: {why}");
            ExitCode::FAILURE
        }
    }
}
