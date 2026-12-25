//! A GitHub that keeps deployments in memory, in place of `gh`'s: it numbers
//! each, holds its state as its newest status leaves it, and fails, or loses
//! its answer to, the writes that a test names.

use std::cell::RefCell;
use std::rc::Rc;

use super::gh::{Backend, Left, New, Payload, Record, Status};

/// How the next write of a kind goes wrong.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Wrong {
    /// A deployment is made, and its answer does not arrive.
    Lost,
    /// A status is refused.
    Status,
}

#[derive(Default)]
struct Held {
    /// Oldest first, each with every status it was given.
    deployments: Vec<(String, Record, Vec<Status>)>,
    made: Vec<New>,
    wrong: Vec<Wrong>,
    asked: usize,
}

#[derive(Clone, Default)]
pub(super) struct Scripted(Rc<RefCell<Held>>);

impl Scripted {
    /// A deployment of `payload` under `of` that GitHub holds already.
    pub fn holds(&self, of: &str, tag: &str, payload: Option<Payload>, state: &str) -> u64 {
        let mut held = self.0.borrow_mut();
        let number = held.deployments.len() as u64 + 1;
        let record = Record {
            number,
            state: state.into(),
            tag: Some(tag.into()),
            payload,
        };
        held.deployments.push((of.into(), record, vec![]));
        number
    }

    pub fn goes_wrong(&self, wrong: Wrong) {
        self.0.borrow_mut().wrong.push(wrong);
    }

    /// Every deployment that was asked for.
    pub fn made(&self) -> Vec<New> {
        self.0.borrow().made.clone()
    }

    /// Each deployment's state, oldest first.
    pub fn states(&self) -> Vec<String> {
        let held = self.0.borrow();
        let states = held.deployments.iter().map(|(_, record, _)| &record.state);
        states.cloned().collect()
    }

    /// Each status that the deployment `number` was given.
    pub fn statuses(&self, number: u64) -> Vec<Status> {
        self.0.borrow().deployments[number as usize - 1].2.clone()
    }

    /// How many times GitHub was asked anything.
    pub fn asked(&self) -> usize {
        self.0.borrow().asked
    }
}

impl Held {
    fn takes(&mut self, wrong: Wrong) -> bool {
        let at = self.wrong.iter().position(|w| *w == wrong);
        at.map(|at| self.wrong.remove(at)).is_some()
    }
}

impl Backend for Scripted {
    fn records(&self, of: &str, _: Left<'_>) -> Result<Vec<Record>, String> {
        let mut held = self.0.borrow_mut();
        held.asked += 1;
        let newest = held.deployments.iter().rev();
        let named = newest.filter(|(name, ..)| name == of);
        Ok(named.map(|(_, record, _)| record.clone()).collect())
    }

    fn create(&self, new: &New, _: Left<'_>) -> Result<u64, String> {
        let number = self.holds(&new.of, &new.tag, Some(new.payload.clone()), "PENDING");
        let mut held = self.0.borrow_mut();
        held.asked += 1;
        held.made.push(new.clone());
        if held.takes(Wrong::Lost) {
            return Err("connection reset by peer".into());
        }
        Ok(number)
    }

    fn status(&self, number: u64, status: &Status, _: Left<'_>) -> Result<(), String> {
        let mut held = self.0.borrow_mut();
        held.asked += 1;
        if held.takes(Wrong::Status) {
            return Err("gh: Server Error (HTTP 502)".into());
        }
        let (_, record, statuses) = &mut held.deployments[number as usize - 1];
        record.state = match status.state {
            "success" => "ACTIVE".into(),
            state => state.to_uppercase(),
        };
        statuses.push(status.clone());
        Ok(())
    }
}
