//! `cli:schema-generated`: fails naming each file of the drive profile's
//! `events/` that is not what weir's generator writes now from timber's
//! store in the published schema set the shell pins.
//! It runs no test and writes nothing, so the gate runs it.

#[path = "schema-generated/check.rs"]
mod check;

use std::process::ExitCode;

fn main() -> ExitCode {
    let generated = check::generated();
    match check::differences(&check::schema(), &generated) {
        Ok(found) if found.is_empty() => {
            println!(
                "schema-generated: {} is what weir writes from the schema",
                generated.display()
            );
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for difference in found {
                eprintln!("schema-generated: {difference}");
            }
            eprintln!(
                "schema-generated: rewrite it with `weir schema gen \"$TIMBER_PUBLISHED_SCHEMAS/stores/timber\" --rust crates/timber/src/profiles/drive_store/drive/events`"
            );
            ExitCode::FAILURE
        }
        Err(why) => {
            eprintln!("schema-generated: {why}");
            ExitCode::FAILURE
        }
    }
}
