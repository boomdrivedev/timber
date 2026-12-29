//! Writes the example of a version's proof that the site's guide to targets
//! shows and of its cases, and one record of each kind, as it is signed and
//! opened, and one error, as the test program `verify` holds its kept files
//! to.

use std::path::Path;

#[path = "../tests/verify/proofs/made.rs"]
mod made;

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(made::KEPT);
    std::fs::create_dir_all(folder.join("cases")).unwrap();
    for (file, bytes) in made::files() {
        std::fs::write(folder.join(file), bytes).unwrap();
    }
    let forms = Path::new(env!("CARGO_MANIFEST_DIR")).join(made::FORMS);
    std::fs::create_dir_all(&forms).unwrap();
    for (file, bytes) in made::forms() {
        std::fs::write(forms.join(file), bytes).unwrap();
    }
}
