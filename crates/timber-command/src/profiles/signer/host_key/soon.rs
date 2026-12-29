//! A store of keys whose reads end within a limit. A read of a locked store
//! can wait on a person at a window that nobody sees, as where the system
//! started the program that asks. weir's read of a tool's secret has no limit,
//! so [`Soon`] waits for it on a thread of its own, and answers unread at the
//! limit (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
//!
//! A read past its limit goes on until the store answers it, and its answer is
//! dropped, which wipes it. Until then each other read is answered at once,
//! so one window waits and never a second. A keep has no limit: one that was
//! left to go on could replace the key that a later run made.

use std::io;
use std::sync::{mpsc, Arc, Mutex, PoisonError, Weak};
use std::thread;
use std::time::Duration;

use weir_attach::{KeyError, Secret, SecretName, SecretStore};

/// `store`, each read of it to `limit`.
pub(super) struct Soon {
    store: Arc<dyn SecretStore>,
    limit: Duration,
    /// What the read that went past its limit holds while it goes on.
    late: Mutex<Weak<()>>,
}

impl Soon {
    pub fn of(store: Arc<dyn SecretStore>, limit: Duration) -> Soon {
        Soon {
            store,
            limit,
            late: Mutex::new(Weak::new()),
        }
    }
}

fn unread(why: String) -> KeyError {
    KeyError::Store {
        run: "the read of the key store".to_string(),
        why,
    }
}

impl SecretStore for Soon {
    fn keep_secret(&self, name: &SecretName, secret: &Secret) -> Result<(), KeyError> {
        self.store.keep_secret(name, secret)
    }

    fn read_secret(&self, name: &SecretName) -> Result<Option<Secret>, KeyError> {
        let late = || self.late.lock().unwrap_or_else(PoisonError::into_inner);
        if late().upgrade().is_some() {
            return Err(unread(
                "waits for the answer to an earlier one, as where the store asks a person to \
                 unlock it"
                    .to_string(),
            ));
        }
        let going = Arc::new(());
        let (answers, answer) = mpsc::channel();
        let (store, asked, held) = (Arc::clone(&self.store), name.clone(), Arc::clone(&going));
        thread::Builder::new()
            .name("key-store-read".to_string())
            .spawn(move || {
                let read = store.read_secret(&asked);
                drop(held);
                let _ = answers.send(read);
            })
            .map_err(|e: io::Error| unread(format!("could not be begun: {}", e.kind())))?;
        match answer.recv_timeout(self.limit) {
            Ok(read) => read,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err(unread("ended with no answer".to_string()))
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                *late() = Arc::downgrade(&going);
                Err(unread(format!(
                    "gave no answer within {} seconds, as where the store asks a person to unlock \
                     it",
                    self.limit.as_secs()
                )))
            }
        }
    }
}
