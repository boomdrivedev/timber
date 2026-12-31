//! Writes the case files of the rule, `tests/cases`, from the table of cases,
//! each with what the module answers now, and takes away the file of a case
//! that is gone. Read what changed before you commit it.

#[path = "../tests/rule/cases.rs"]
mod cases;
#[path = "../tests/rule/files.rs"]
mod files;
#[path = "../tests/rule/given.rs"]
mod given;

fn main() -> std::io::Result<()> {
    let cases = cases::all();
    let folder = files::folder();
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::create_dir_all(&folder)?;
    for (name, asked) in &cases {
        std::fs::write(folder.join(format!("{name}.json")), files::text(asked))?;
    }
    println!("{} holds {} case files", folder.display(), cases.len());
    Ok(())
}
