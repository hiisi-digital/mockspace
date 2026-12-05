//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Law 8 of the contract suite: the rows read do not depend on how they are split into files.

use super::super::carrier::Capacity;
use super::super::raw::Raw;
use super::{CarrierFixture, Spec, full, read, spec};

/// Every partition of `0..n` into non-empty blocks, each block in ascending order, the blocks in
/// the order of their first member: one for each restricted growth string of length `n`.
pub fn partitions(n: usize) -> Vec<Vec<Vec<usize>>> {
    let mut out = Vec::new();
    let mut blocks: Vec<Vec<usize>> = Vec::new();
    grow(0, n, &mut blocks, &mut out);
    out
}

fn grow(i: usize, n: usize, blocks: &mut Vec<Vec<usize>>, out: &mut Vec<Vec<Vec<usize>>>) {
    if i == n {
        out.push(blocks.clone());
        return;
    }
    for b in 0 ..= blocks.len() {
        if b == blocks.len() {
            blocks.push(vec![i]);
        } else {
            blocks[b].push(i);
        }
        grow(i + 1, n, blocks, out);
        if blocks[b].len() == 1 {
            blocks.pop();
        } else {
            blocks[b].pop();
        }
    }
}

/// The five rows the law splits: three of `every`, one of which is refused for a value out of its
/// bounds, and two of `vocab`, interleaved so a file of one block holds both kinds.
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
/// the kinds of refusal, sorted.
type Answer = (Vec<String>, Vec<&'static str>);

fn answer<C: CarrierFixture>(c: &C, files: &[Vec<Spec>]) -> Answer {
    let written: Vec<(String, Vec<u8>)> = files
        .iter()
        .enumerate()
        .map(|(i, rows)| (format!("part/{i}.x"), c.write(rows)))
        .collect();
    let refs: Vec<(&str, Vec<u8>)> = written
        .iter()
        .map(|(p, b)| (p.as_str(), b.clone()))
        .collect();
    let reg = read(c, &refs);
    let rows = reg
        .rows()
        .map(|r| format!("{:?} {:?}", r.id(), r.fields()))
        .collect();
    let mut refused: Vec<&'static str> = reg.refusals().iter().map(|r| r.kind()).collect();
    refused.sort_unstable();
    (rows, refused)
}

/// The rows read are the same, by id and fields, and so are the kinds of refusal, for every
/// partition of the rows into files the carrier's capacity allows, with the files in order and
/// reversed and with each file's rows reversed.
pub fn split<C: CarrierFixture>(c: &C) -> Result<(), String> {
    let rows = rows();
    let all: Vec<Vec<Vec<usize>>> = match c.capacity() {
        Capacity::Many => partitions(rows.len()),
        Capacity::One => vec![(0 .. rows.len()).map(|i| vec![i]).collect()],
    };
    let singles: Vec<Vec<Spec>> = rows.iter().map(|s| vec![s.clone()]).collect();
    let expected = answer(c, &singles);
    if expected.0.len() != 4 || expected.1 != ["value-out-of-bounds"] {
        return Err(format!(
            "the rows split one a file are not the four rows and the one refusal written: \
             {expected:?}"
        ));
    }
    for blocks in &all {
        let files: Vec<Vec<Spec>> = blocks
            .iter()
            .map(|b| b.iter().map(|&i| rows[i].clone()).collect())
            .collect();
        let mut backward = files.clone();
        backward.reverse();
        let turned: Vec<Vec<Spec>> = files
            .iter()
            .map(|f| f.iter().rev().cloned().collect())
            .collect();
        for (how, split) in
            [("in order", files), ("files reversed", backward), ("rows reversed", turned)]
        {
            let got = answer(c, &split);
            if got != expected {
                return Err(format!(
                    "the rows read depend on how they are split into files: {blocks:?} {how} \
                     gave {got:?}, a file a row gave {expected:?}"
                ));
            }
        }
    }
    Ok(())
}
