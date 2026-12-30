//! The key by which this computer's own sluice signs its results: the one
//! that `[signing]` of its host file names, `sluice/config.toml` beside
//! timber's own configuration folder. A result with no address counts by that
//! key alone in a repository that has none
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use timber_seams::domain::KeyLine;
use timber_seams::{SeamResult, SignerId};

use crate::bindings::{path_of, unreadable};
use crate::profiles::signer::host_key::HostKey;

/// The table that names the key, as sluice's host file writes it.
const SIGNING: &str = "[signing]";

/// sluice's host file beside timber's bindings file `file`, whose folder lies
/// in the same folder of the user's configuration.
pub fn host_file(file: &Path) -> Option<PathBuf> {
    let config = file.parent()?.parent()?;
    Some(config.join("sluice").join("config.toml"))
}

/// The public half of the key that `[signing]` of sluice's host file at `file`
/// names, a path beginning `~/` read against `home`; none where there is no
/// such file, or it names no `[signing]`, since sluice then signs nothing.
/// Unreadable where the file, the table or the key cannot be read.
pub fn own_key(file: &Path, home: Option<&Path>) -> SeamResult<Option<KeyLine>> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(unreadable(file, None, e.to_string())),
    };
    let tables: toml::Table =
        toml::from_str(&text).map_err(|e| unreadable(file, None, e.to_string()))?;
    let Some(signing) = tables.get("signing") else {
        return Ok(None);
    };
    let text = |key: &str| {
        signing
            .get(key)
            .and_then(toml::Value::as_str)
            .ok_or_else(|| {
                let said = format!("{SIGNING} names no {key} in a string");
                unreadable(file, Some(SIGNING), said)
            })
    };
    let signer = SignerId::new(text("signer")?);
    let key = path_of(file, home, SIGNING, text("key")?)?;
    HostKey::new(signer, key).made().map(Some)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use ssh_key::rand_core::OsRng;
    use ssh_key::{Algorithm, LineEnding, PrivateKey};
    use timber_seams::SeamError;

    use super::*;

    /// A result's key is the one that sluice's own `[signing]` names, given as
    /// a signer's listing gives it; a computer whose sluice signs nothing has
    /// none, and a key that is not there is no "none".
    #[test]
    fn the_key_is_the_one_that_sluices_own_file_names() {
        let home = tempfile::tempdir().unwrap();
        let bindings = home.path().join(".config/timber/config.toml");
        let file = host_file(&bindings).unwrap();
        assert_eq!(file, home.path().join(".config/sluice/config.toml"));
        let read = || own_key(&file, Some(home.path()));
        assert_eq!(read(), Ok(None));

        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[peers]\nname = \"box\"\n").unwrap();
        assert_eq!(read(), Ok(None));

        let signing = "[signing]\nsigner = \"box\"\nkey = \"~/.config/sluice/signing\"\n";
        fs::write(&file, signing).unwrap();
        assert!(matches!(read(), Err(SeamError::Absent(_))), "{:?}", read());

        let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
        let path = home.path().join(".config/sluice/signing");
        fs::write(&path, key.to_openssh(LineEnding::LF).unwrap().as_bytes()).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let line = key.public_key().to_openssh().unwrap();
        assert_eq!(read(), Ok(Some(KeyLine::new(line.trim_end()))));

        fs::write(&file, "[signing]\nsigner = \"box\"\n").unwrap();
        assert!(matches!(read(), Err(SeamError::Unreadable(_))));
    }
}
