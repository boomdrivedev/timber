//! Who hears what the host's own ledger tells a person and that refuses
//! nothing: standard error in a command, and in the serving process, whose
//! standard error no one reads, whoever asked, with the answer to their ask.
//!
//! An answer is made on one thread, from its ask to its last read of the
//! ledger, so who hears is kept for the thread while the answer is made. A
//! ledger that a binding opens far below the ask tells it there, with no
//! binding or store between them that carries the words.

use std::cell::RefCell;

/// Who hears the ledger while an answer is made.
enum Hearer {
    /// The asker, once the answer is made, with the words so far.
    Asker(Vec<String>),
    /// Nobody: what is answered has no place for words.
    Nobody,
}

thread_local! {
    static HEARER: RefCell<Option<Hearer>> = const { RefCell::new(None) };
}

/// The hearer before, put back once an answer is made, or failed.
struct Before(Option<Hearer>);

impl Before {
    fn hearing(hearer: Hearer) -> Before {
        Before(HEARER.with(|now| now.replace(Some(hearer))))
    }
}

impl Drop for Before {
    fn drop(&mut self) {
        HEARER.with(|now| now.replace(self.0.take()));
    }
}

/// `answer`, and what the ledger told while it was made, each words once, for
/// the asker to be given with it.
pub fn with_words<T>(answer: impl FnOnce() -> T) -> (T, Vec<String>) {
    let _before = Before::hearing(Hearer::Asker(Vec::new()));
    let answer = answer();
    let words = HEARER.with(|now| match now.replace(None) {
        Some(Hearer::Asker(words)) => words,
        _ => Vec::new(),
    });
    (answer, words)
}

/// `answer`, whose form has no place for words: what the ledger tells while it
/// is made waits for an answer that has one.
pub fn with_no_words<T>(answer: impl FnOnce() -> T) -> T {
    let _before = Before::hearing(Hearer::Nobody);
    answer()
}

/// `words` told to whoever hears the ledger now, standard error where no
/// answer is made; whether someone hears them.
pub(super) fn tell(words: &str) -> bool {
    HEARER.with(|now| match now.borrow_mut().as_mut() {
        None => {
            eprintln!("{words}");
            true
        }
        Some(Hearer::Asker(told)) => {
            if !told.iter().any(|before| before == words) {
                told.push(words.to_string());
            }
            true
        }
        Some(Hearer::Nobody) => false,
    })
}
