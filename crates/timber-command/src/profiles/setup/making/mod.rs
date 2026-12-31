//! What makes a place, a key and a sign-in for `timber init`: the runs of a
//! definition that timber ships, behind the trait [`Maker`]
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
//! No code here names a provider: what differs between two is in their
//! definitions ([`crate::profiles::target::adapter::making`]).
//!
//! | module | what it holds |
//! |---|---|
//! | [`programs`] | the runs: which program, what it sees, what it answers |
//! | [`apart`] | a terminal of the runs' own, where a provider's app asks anew |
//! | [`session`] | the records of an open session, and of a thing whose making began |
//!
//! Every value that a run prints goes from its pipe into [`Hidden`], and into
//! no words, file or argument
//! (no-tool-repeats-a-secret-or-a-private-name).

pub mod apart;
pub mod programs;
pub mod session;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::BTreeMap;

use self::session::Begun;
use super::Hidden;
use crate::profiles::target::adapter::definition::{Definition, Run};
use crate::profiles::target::adapter::making::{Consent, Items, Key, Place, Session};

/// What a definition makes, or tries: its place, or its key for one variable.
#[derive(Clone, Copy, Debug)]
pub enum Of<'a> {
    Place(&'a Definition, &'a Place),
    Key(&'a Definition, &'a str, &'a Key),
    /// What the place holds, which nothing makes: read as SecretSpec reads it.
    Held(&'a Definition, &'a Place),
}

impl<'a> Of<'a> {
    pub fn definition(self) -> &'a Definition {
        match self {
            Of::Place(definition, _) | Of::Key(definition, _, _) | Of::Held(definition, _) => {
                definition
            }
        }
    }

    /// The variable of a key; none of a place.
    pub fn variable(self) -> Option<&'a str> {
        match self {
            Of::Place(..) | Of::Held(..) => None,
            Of::Key(_, variable, _) => Some(variable),
        }
    }

    /// The provider's name, as a person reads it.
    pub fn provider(self) -> &'a str {
        match self {
            Of::Place(_, place) | Of::Held(_, place) => &place.provider,
            Of::Key(_, _, key) => &key.words.provider,
        }
    }

    pub fn accounts(self) -> Option<&'a Items> {
        match self {
            Of::Place(_, place) => place.accounts.as_ref(),
            Of::Held(..) => None,
            Of::Key(_, _, key) => key.accounts.as_ref(),
        }
    }

    /// How the provider asks the person; none of what nothing makes.
    pub fn consent(self) -> Option<Consent> {
        match self {
            Of::Place(_, place) => Some(place.consent),
            Of::Held(..) => None,
            Of::Key(_, _, key) => key.makes.as_ref().map(|makes| makes.consent),
        }
    }

    pub fn session(self) -> Option<&'a Session> {
        match self {
            Of::Place(_, place) => place.session.as_ref(),
            Of::Held(..) => None,
            Of::Key(_, _, key) => key.makes.as_ref()?.session.as_ref(),
        }
    }

    /// The variables of the shell's that its runs see beside the few that every
    /// program sees: those that its definition names, and its own.
    fn pass_env(self) -> impl Iterator<Item = &'a String> {
        let own: &[String] = match self {
            Of::Place(..) => &[],
            Of::Held(_, place) => &place.held.pass_env,
            Of::Key(_, _, key) => &key.pass_env,
        };
        self.definition().pass_env.iter().chain(own)
    }

    fn env(self) -> &'a BTreeMap<String, String> {
        match self {
            Of::Place(_, place) => &place.env,
            Of::Held(_, place) => &place.held.env,
            Of::Key(_, _, key) => &key.env,
        }
    }
}

/// Whether a first use of `key` needs an account.
pub fn needs_account(key: &Key) -> bool {
    let named = |text: &String| text.contains("{{account}}");
    let in_a_run = |run: &Run| run.iter().any(named);
    key.tries
        .as_ref()
        .is_some_and(|runs| runs.iter().any(in_a_run) || key.env.values().any(named))
}

/// The value of each placeholder that is known so far, by its name.
pub type Known = BTreeMap<String, String>;

/// An account or a place, as its provider lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
}

/// Why a thing was not done, and what that leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The provider or its program refused it.
    Refused,
    /// No program could be had to do it.
    NoProgram,
    /// The provider may hold the thing, and timber has no value of it.
    Left,
}

/// A thing that was not done, in the words of the program that refused it,
/// which hold no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Not {
    pub said: String,
    pub cause: Cause,
}

impl Not {
    pub fn refused(said: impl Into<String>) -> Not {
        Not {
            said: said.into(),
            cause: Cause::Refused,
        }
    }

    pub fn no_program(said: impl Into<String>) -> Not {
        Not {
            said: said.into(),
            cause: Cause::NoProgram,
        }
    }
}

/// What makes things at a provider, and its sessions there.
pub trait Maker {
    /// Each session that an earlier run left open, closed; why not for each
    /// that would not close, whose record is kept.
    fn close_left(&self) -> Vec<String>;

    /// A session for `of`, where its definition names one and none is open.
    fn open(&self, of: Of<'_>) -> Result<(), Not>;

    /// Every session that this run opened, closed; why not for each that would
    /// not close, or that may stand though its opening was refused.
    fn close(&self) -> Vec<String>;

    /// The accounts that the person has, by timber's session, or that the
    /// pasted `key` reaches; none where the definition does not ask.
    fn accounts(&self, of: Of<'_>, known: &Known, key: Option<&Hidden>) -> Result<Vec<Item>, Not>;

    /// The places that the account holds.
    fn list(&self, of: Of<'_>, known: &Known) -> Result<Vec<Item>, Not>;

    /// The items that the place of `of` holds, by SecretSpec's names for them.
    fn held(&self, of: Of<'_>, known: &Known) -> Result<Vec<Item>, Not>;

    /// What the place says of who made it.
    fn mark(&self, of: Of<'_>, known: &Known) -> Result<String, Not>;

    /// The place made, with its mark, and its id.
    fn make_place(&self, of: Of<'_>, known: &Known) -> Result<String, Not>;

    /// A sign-in made: each of its values, by SecretSpec's name.
    fn make_sign_in(&self, of: Of<'_>, known: &Known) -> Result<BTreeMap<String, Hidden>, Not>;

    fn make_key(&self, of: Of<'_>, known: &Known) -> Result<Hidden, Not>;

    /// A first use of `key`, again for at most 30 seconds where it was
    /// `just_made`; done where the definition names none.
    fn try_key(&self, of: Of<'_>, known: &Known, key: &Hidden, just_made: bool) -> Result<(), Not>;

    /// `begun` recorded before its making starts, and its record: a run that is
    /// cut off leaves it, so the next can name what may stand at the provider.
    /// Where it cannot be recorded, the thing is not to be made.
    fn begin(&self, begun: &Begun) -> Result<String, Not>;

    /// The record of a thing that is kept, was never made, or was named to the
    /// person, dropped.
    fn forget(&self, record: &str);

    /// Each thing that an earlier run began and that no run knows to be kept,
    /// by its record; why not where the records do not read.
    fn left(&self) -> Result<BTreeMap<String, Begun>, String>;

    /// The account in which an earlier run found the place at `address`,
    /// which the address does not name.
    fn account_of(&self, address: &str) -> Option<String>;

    /// `account` kept for [`account_of`](Maker::account_of). One that cannot
    /// be kept costs the next run a question, and no more.
    fn keep_account(&self, address: &str, account: &str);
}
