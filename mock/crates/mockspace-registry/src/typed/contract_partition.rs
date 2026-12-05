//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Law 8 of the contract suite: the rows read do not depend on how they are split into files.

use super::super::carrier::Capacity;
use super::super::kinds::Kinds;
use super::super::raw::Raw;
use super::super::registry::Registry;
use super::super::row::Origin;
use super::{CarrierFixture, Spec, full, kinds, spec};

/// Every way to write the rows `0..n` as an ordered list of files, each an ordered list of one row
/// or more: every order of the rows, cut into consecutive runs in every way. Each split comes once,
/// so every partition of the rows into files comes in every order of its files and of each file's
/// rows: `n! * 2^(n-1)` splits.
pub fn splits(n: usize) -> Vec<Vec<Vec<usize>>> {
    let mut out = Vec::new();
    for order in orders(n) {
        for cuts in 0 .. 1usize << n.saturating_sub(1) {
            let mut files: Vec<Vec<usize>> = Vec::new();
            for (i, &row) in order.iter().enumerate() {
                if i == 0 || cuts & (1 << (i - 1)) != 0 {
                    files.push(Vec::new());
                }
                if let Some(file) = files.last_mut() {
                    file.push(row);
                }
            }
            out.push(files);
        }
    }
    out
}

/// Every order of `0..n`.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for shorter in orders(n - 1) {
        for at in 0 ..= shorter.len() {
            let mut o = shorter.clone();
            o.insert(at, n - 1);
            out.push(o);
        }
    }
    out
}

/// The five rows the law splits: three of `every`, one of which is refused for a value out of its
/// bounds, and two of `vocab`, interleaved so a file of more than one row can hold both kinds.
fn rows() -> Vec<Spec> {
    let every = |key: &str| {
        let mut s = full();
        s.key = Some(key.into());
        s
    };
    let vocab = |key: &str| {
        spec("vocab", key, &[
            ("kind", Raw::Str("phase".into())),
            ("name", Raw::Str("Mode".into())),
            ("what", Raw::Str("one".into())),
        ])
    };
    let mut out_of_bounds = every("c");
    out_of_bounds.fields.retain(|(n, _)| n != "small");
    out_of_bounds.fields.push(("small".into(), Raw::Int(10)));
    vec![every("a"), vocab("x"), every("b"), vocab("y"), out_of_bounds]
}

/// What a read of the registry gives, for comparing two splits: every row by id and fields, and
/// every refusal by its kind and what it says past its place, sorted, so the refused row's id is
/// compared too.
type Answer = (Vec<String>, Vec<(&'static str, String)>);

fn answer<C: CarrierFixture>(c: &C, kinds: &Kinds, files: &[Vec<Spec>]) -> Answer {
    let mut reg = Registry::new(kinds.clone());
    for (i, rows) in files.iter().enumerate() {
        reg.gather(&Origin::Own, c, &format!("part/{i}.x"), &c.write(rows));
    }
    let reg = reg.close();
    let rows = reg
        .rows()
        .map(|r| format!("{}::{} {:?}", r.id().kind(), r.id().key(), r.fields()))
        .collect();
    let mut refused: Vec<(&'static str, String)> = reg
        .refusals()
        .iter()
        .map(|r| (r.kind(), r.detail()))
        .collect();
    refused.sort();
    (rows, refused)
}

/// The rows read are the same, by id and fields, and so are the refusals, by kind and the row they
/// name, for every split of the rows into files the carrier's capacity allows: with many rows a
/// file, every partition in every order of its files and of each file's rows; with one, every
/// order of the files.
pub fn split<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let rows = rows();
    let kinds = kinds();
    let singles: Vec<Vec<Spec>> = rows.iter().map(|s| vec![s.clone()]).collect();
    let expected = answer(c, &kinds, &singles);
    let written = ["every::a", "every::b", "vocab::x", "vocab::y"];
    let refused_c = matches!(
        expected.1.as_slice(),
        [("value-out-of-bounds", said)] if said.contains("every::c")
    );
    if expected.0.len() != written.len()
        || !written
            .iter()
            .all(|id| expected.0.iter().any(|r| r.starts_with(&format!("{id} "))))
        || !refused_c
    {
        return Err(format!(
            "the rows read one a file are not the four rows and the one refusal of `every::c` \
             written: {expected:?}"
        ));
    }
    for files in splits(rows.len()) {
        if c.capacity() == Capacity::One && files.iter().any(|f| f.len() > 1) {
            continue;
        }
        if files.iter().enumerate().all(|(i, f)| f == &[i]) {
            continue;
        }
        let split: Vec<Vec<Spec>> = files
            .iter()
            .map(|f| f.iter().map(|&i| rows[i].clone()).collect())
            .collect();
        let got = answer(c, &kinds, &split);
        if got != expected {
            return Err(format!(
                "the rows read depend on how they are split into files: {files:?} gave {got:?}, \
                 a file a row gave {expected:?}"
            ));
        }
    }
    Ok(())
}
