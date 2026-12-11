//! The seam of the tests of the directory write: it counts the steps and faults the one asked for.

use std::cell::{Cell, RefCell};
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::Path;

use super::DirStore;
use super::seam::{Fs, Seam};
use super::write::apply_with;
use crate::edit::Edit;
use crate::error::StoreError;
use crate::mode::Asked;

/// What a test makes a step do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// The step fails as the filesystem would.
    Fail,
    /// The call ends at the step as a killed process does.
    Kill,
}

/// The payload that ends a call at a step.
struct Killed;

/// The seam that counts its steps, and faults the `n`th, counted from 1.
pub(super) struct At {
    n:              usize,
    fault:          Fault,
    pub(super) log: RefCell<Vec<&'static str>>,
    count:          Cell<usize>,
}

impl At {
    pub(super) fn only(n: usize, fault: Fault) -> Self {
        Self {
            n,
            fault,
            log: RefCell::new(Vec::new()),
            count: Cell::new(0),
        }
    }

    pub(super) fn never() -> Self {
        Self::only(usize::MAX, Fault::Fail)
    }

    fn step(&self, name: &'static str) -> io::Result<()> {
        self.log.borrow_mut().push(name);
        let n = self.count.get() + 1;
        self.count.set(n);
        if n != self.n {
            return Ok(());
        }
        match self.fault {
            Fault::Fail => Err(io::Error::other("injected")),
            Fault::Kill => resume_unwind(Box::new(Killed)),
        }
    }
}

impl Seam for At {
    fn stage(&self, at: &Path, bytes: &[u8], base: Option<u32>, asked: Asked) -> io::Result<()> {
        self.step("stage")?;
        Fs.stage(at, bytes, base, asked)
    }

    fn remove_file(&self, at: &Path) -> io::Result<()> {
        self.step("remove")?;
        Fs.remove_file(at)
    }

    fn remove_dir(&self, at: &Path) -> io::Result<()> {
        self.step("rmdir")?;
        Fs.remove_dir(at)
    }

    fn create_dir(&self, at: &Path) -> io::Result<()> {
        self.step("mkdir")?;
        Fs.create_dir(at)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.step("rename")?;
        Fs.rename(from, to)
    }
}

#[derive(Debug)]
pub(super) enum Outcome {
    Wrote(bool),
    Failed(StoreError),
    Killed,
}

pub(super) fn run(store: &DirStore, edit: &Edit, seam: &dyn Seam) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| apply_with(store, edit, seam))) {
        Ok(Ok(changed)) => Outcome::Wrote(changed),
        Ok(Err(e)) => Outcome::Failed(e),
        Err(payload) if payload.is::<Killed>() => Outcome::Killed,
        Err(payload) => resume_unwind(payload),
    }
}

pub(super) fn clean(store: &DirStore, edit: &Edit) -> bool {
    match run(store, edit, &Fs) {
        Outcome::Wrote(changed) => changed,
        other => panic!("a clean call did not write: {other:?}"),
    }
}
