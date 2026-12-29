//! The one script every fake shares: faults a test sets on an operation,
//! refused or unreadable with the source's words, once or until healed;
//! and the record of every operation asked, in order, with what it was
//! given and what it answered.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::Serialize;
use serde_json::Value;
use timber_seams::envelope::text::Texts;
use timber_seams::{Seam, SeamError, SeamResult, Source, Why};

/// The profile name every fake answers as.
pub const PROFILE: &str = "fake";

/// What a faulted operation answers, with the words the test gives as the
/// source's own, which it answers verbatim
/// (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    Refused(String),
    Unreadable(String),
}

/// How long a fault holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Times {
    /// The next asking only.
    Once,
    /// Every asking until [`Fake::heal`].
    UntilHealed,
    /// The next asking answers, and every one after it faults until
    /// [`Fake::heal`].
    AfterNext,
}

/// One operation asked of a fake: which, what it was given and what it
/// answered, each as its machine-readable form.
#[derive(Clone, Debug, PartialEq)]
pub struct Call<Op> {
    pub op: Op,
    pub given: Value,
    pub answer: SeamResult<Value>,
}

thread_local! {
    /// How many operations the fakes of this thread were asked.
    static ASKED: Cell<u64> = const { Cell::new(0) };
}

/// A fake's faults and its record, `order` the place of each call among
/// those of every fake of its thread.
pub struct Script<Op> {
    source: Source,
    faults: Vec<(Op, Fault, Times)>,
    calls: Vec<Call<Op>>,
    order: Vec<u64>,
}

impl<Op: Copy + PartialEq> Script<Op> {
    pub fn new(seam: Seam) -> Self {
        Script::named(seam, PROFILE)
    }

    /// A script whose every answer names `profile` in place of
    /// [`PROFILE`], as a second fake of one seam answers.
    pub fn named(seam: Seam, profile: &str) -> Self {
        Script {
            source: Source::new(seam, profile),
            faults: Vec::new(),
            calls: Vec::new(),
            order: Vec::new(),
        }
    }

    /// The seam and profile every answer of this fake names.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// `op` answers `fault` from its next asking, for as long as `times`
    /// says; faults set on one operation answer in the order set.
    pub fn fault(&mut self, op: Op, fault: Fault, times: Times) {
        self.faults.push((op, fault, times));
    }

    /// Every fault set on `op` lifted.
    pub fn heal(&mut self, op: Op) {
        self.faults.retain(|(o, _, _)| *o != op);
    }

    /// Every operation asked, in order.
    pub fn calls(&self) -> &[Call<Op>] {
        &self.calls
    }

    /// `op` asked: the fault set on it, answered before `act` touches
    /// `state`, so a refused put holds nothing; otherwise what `act`
    /// answers. Recorded either way. `what` is what the operation reads,
    /// named in an unreadable answer.
    pub fn ask<S, T: Serialize>(
        &mut self,
        state: &mut S,
        op: Op,
        given: Value,
        what: impl Into<String>,
        act: impl FnOnce(&mut S, &Source) -> SeamResult<T>,
    ) -> SeamResult<T> {
        let answer = match self.take(op) {
            Some(Fault::Refused(words)) => {
                Err(SeamError::refused(&self.source, Why::Said, Some(words)))
            }
            Some(Fault::Unreadable(words)) => {
                Err(SeamError::unreadable(&self.source, what, Some(words)))
            }
            None => act(state, &self.source),
        };
        self.order.push(ASKED.replace(ASKED.get() + 1));
        self.calls.push(Call {
            op,
            given,
            answer: match &answer {
                Ok(value) => Ok(serde_json::to_value(value).expect("a seam's answer serializes")),
                Err(not) => Err(not.clone()),
            },
        });
        answer
    }

    fn take(&mut self, op: Op) -> Option<Fault> {
        taken(&mut self.faults, op)
    }
}

/// The fault this asking of `of` answers with, the first of `faults` set
/// on it, held or lifted as its [`Times`] says; none where it answers.
pub(crate) fn taken<K: PartialEq>(faults: &mut Vec<(K, Fault, Times)>, of: K) -> Option<Fault> {
    let i = faults.iter().position(|(k, _, _)| *k == of)?;
    match faults[i].2 {
        Times::Once => Some(faults.remove(i).1),
        Times::UntilHealed => Some(faults[i].1.clone()),
        Times::AfterNext => {
            faults[i].2 = Times::UntilHealed;
            None
        }
    }
}

/// An answer that is an envelope or a list of them, which a call records by
/// the envelopes' own bytes.
#[derive(Serialize)]
#[serde(bound = "")]
pub(crate) struct InText<T: Texts>(#[serde(with = "timber_seams::envelope::text")] pub T);

/// A fake: its seam's state and its script, shared by every clone, so a
/// test keeps one handle and binds another.
pub struct Fake<S, Op>(Rc<RefCell<(S, Script<Op>)>>);

impl<S, Op> Clone for Fake<S, Op> {
    fn clone(&self) -> Self {
        Fake(Rc::clone(&self.0))
    }
}

impl<S, Op: Copy + PartialEq> Fake<S, Op> {
    pub(crate) fn with(seam: Seam, state: S) -> Self {
        Fake(Rc::new(RefCell::new((state, Script::new(seam)))))
    }

    /// A fake answering as `profile` in place of [`PROFILE`].
    pub(crate) fn with_profile(seam: Seam, profile: &str, state: S) -> Self {
        Fake(Rc::new(RefCell::new((state, Script::named(seam, profile)))))
    }

    /// The seam and profile every answer of this fake names.
    pub fn source(&self) -> Source {
        self.0.borrow().1.source().clone()
    }

    /// `op` answers `fault` from its next asking, for as long as `times`
    /// says.
    pub fn fault(&self, op: Op, fault: Fault, times: Times) {
        self.0.borrow_mut().1.fault(op, fault, times);
    }

    /// Every fault set on `op` lifted.
    pub fn heal(&self, op: Op) {
        self.0.borrow_mut().1.heal(op);
    }

    /// Every operation asked of this fake through any handle, in order.
    pub fn calls(&self) -> Vec<Call<Op>> {
        self.0.borrow().1.calls().to_vec()
    }

    /// Every operation asked of this fake, each with its place among those
    /// asked of every fake of this thread, by which the calls of two fakes
    /// sort into one order.
    pub fn in_order(&self) -> Vec<(u64, Call<Op>)> {
        let script = &self.0.borrow().1;
        script.order.iter().copied().zip(self.calls()).collect()
    }

    pub(crate) fn ask<T: Serialize>(
        &self,
        op: Op,
        given: Value,
        what: impl Into<String>,
        act: impl FnOnce(&mut S, &Source) -> SeamResult<T>,
    ) -> SeamResult<T> {
        let (state, script) = &mut *self.0.borrow_mut();
        script.ask(state, op, given, what, act)
    }

    /// The state, for a scripting method to set.
    pub(crate) fn state(&self) -> std::cell::RefMut<'_, S> {
        std::cell::RefMut::map(self.0.borrow_mut(), |(state, _)| state)
    }
}
