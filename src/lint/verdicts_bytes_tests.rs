//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A record of any bytes in the store: replayed whole, a magic inside a value stepped over, a
//! damaged record lost alone, a key that is not text refused.

use super::tests::{pack_path, store};
use super::*;

/// The bytes the store writes for one record of any bytes, read off a store of their own.
fn record_of_bytes(parts: &[&[u8]], value: &[u8]) -> Vec<u8> {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let s = store(dir.path(), "");
    s.remember_bytes(&s.digest(parts), value);
    fs::read(pack_path(&s)).unwrap()
}

/// Every byte value, in order and then reversed, so no byte is left out of a value.
fn every_byte() -> Vec<u8> {
    let up: Vec<u8> = (0 ..= 255u8).collect();
    [up.clone(), up.into_iter().rev().collect()].concat()
}

/// A record's value may be any bytes, and what is read back is what was written, whole, from a
/// store opened afresh: bytes that are not text, the magic, every byte value, nothing at all.
#[test]
fn a_record_of_any_bytes_is_replayed_whole() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let values: Vec<Vec<u8>> = vec![
        every_byte(),
        vec![0xFF, 0xFE, 0x00, 0xC3],
        record::MAGIC.to_vec(),
        Vec::new(),
        b"plain text".to_vec(),
    ];
    let s = store(dir.path(), "");
    for (n, v) in values.iter().enumerate() {
        s.remember_bytes(&s.digest(&[&[n as u8]]), v);
    }
    for reader in [s, store(dir.path(), "")] {
        for (n, v) in values.iter().enumerate() {
            assert_eq!(
                reader
                    .replay_bytes(&reader.digest(&[&[n as u8]]))
                    .as_deref(),
                Some(v.as_slice()),
                "value {n}"
            );
        }
    }
    let again = store(dir.path(), "");
    assert_eq!(
        again.replay(&again.digest(&[&[4]])).as_deref(),
        Some("plain text"),
        "a value that is text is a verdict, read as text"
    );
    for n in 0 .. 4u8 {
        let key = again.digest(&[&[n]]);
        if std::str::from_utf8(&values[n as usize]).is_ok() {
            continue;
        }
        assert_eq!(
            again.replay(&key),
            None,
            "value {n}: not text is no verdict"
        );
    }
}

/// A magic inside a value is never looked for in a record that is whole: the record is stepped
/// over by its lengths, so a record forged inside a value is no record of the file.
#[test]
fn a_magic_inside_a_value_is_stepped_over() {
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let s = store(dir.path(), "");
    let forged = record_of_bytes(&[b"forged"], b"not a record of this file");
    let value = [b"head".as_slice(), &record::MAGIC, &forged, &record::MAGIC, b"tail"].concat();
    let before = s.digest(&[b"before"]);
    let holder = s.digest(&[b"holder"]);
    let after = s.digest(&[b"after"]);
    s.remember_bytes(&before, b"one");
    s.remember_bytes(&holder, &value);
    s.remember_bytes(&after, b"two");
    let again = store(dir.path(), "");
    assert_eq!(
        again.replay_bytes(&holder).as_deref(),
        Some(value.as_slice())
    );
    assert_eq!(
        again.replay_bytes(&before).as_deref(),
        Some(b"one".as_slice())
    );
    assert_eq!(
        again.replay_bytes(&after).as_deref(),
        Some(b"two".as_slice())
    );
    assert_eq!(
        again.replay_bytes(&again.digest(&[b"forged"])),
        None,
        "the record inside the value was read as one of the file"
    );
    assert_eq!(
        parse(&fs::read(pack_path(&again)).unwrap()).len(),
        3,
        "three records in the file, and the forged one among none of them"
    );
}

/// A record damaged at any byte, before one whose value holds the magic and a forged record, is
/// lost alone: the one after it is read whole, and so is the one after that.
#[test]
fn a_damaged_record_before_one_whose_value_holds_the_magic_loses_only_itself() {
    let forged = record_of_bytes(&[b"forged"], b"not a record of this file");
    let value = [record::MAGIC.as_slice(), &forged, &[0xFF, 0x00], &record::MAGIC].concat();
    let (a, b, c) = (
        record_of_bytes(&[b"a"], b"damaged"),
        record_of_bytes(&[b"b"], &value),
        record_of_bytes(&[b"c"], &every_byte()),
    );
    for at in 0 .. a.len() {
        let dir = mockspace_manifest::scratch::tempdir().unwrap();
        let s = store(dir.path(), "");
        let mut changed = a.clone();
        changed[at] = if changed[at] == 0 { 1 } else { 0 };
        fs::create_dir_all(pack_path(&s).parent().unwrap()).unwrap();
        fs::write(pack_path(&s), [changed.as_slice(), &b, &c].concat()).unwrap();
        let again = store(dir.path(), "");
        assert_eq!(
            again.replay_bytes(&again.digest(&[b"a"])),
            None,
            "byte {at}: the damaged record is no value"
        );
        assert_eq!(
            again.replay_bytes(&again.digest(&[b"b"])).as_deref(),
            Some(value.as_slice()),
            "byte {at}: the record holding the magic is read whole"
        );
        assert_eq!(
            again.replay_bytes(&again.digest(&[b"c"])).as_deref(),
            Some(every_byte().as_slice()),
            "byte {at}: the record after it is read whole"
        );
        assert_eq!(
            again.replay_bytes(&again.digest(&[b"forged"])),
            None,
            "byte {at}: a record forged inside a value was read as one"
        );
    }
}

/// A whole record whose key is not text is refused, and is stepped over by its lengths like any
/// other whole record: what its value holds is no record of the file, and the records on either
/// side of it are read.
#[test]
fn a_key_that_is_not_text_is_refused_and_its_record_stepped_over() {
    let forged = record_of_bytes(&[b"forged"], b"not a record of this file");
    let foreign = record::encode_bytes(&[0xFF, 0xFE, 0xC3], &forged).unwrap();
    let (a, c) = (
        record_of_bytes(&[b"a"], b"before"),
        record_of_bytes(&[b"c"], b"after"),
    );
    let dir = mockspace_manifest::scratch::tempdir().unwrap();
    let s = store(dir.path(), "");
    fs::create_dir_all(pack_path(&s).parent().unwrap()).unwrap();
    fs::write(pack_path(&s), [a.as_slice(), &foreign, &c].concat()).unwrap();
    let again = store(dir.path(), "");
    assert_eq!(
        again.replay_bytes(&again.digest(&[b"a"])).as_deref(),
        Some(b"before".as_slice())
    );
    assert_eq!(
        again.replay_bytes(&again.digest(&[b"c"])).as_deref(),
        Some(b"after".as_slice())
    );
    assert_eq!(
        again.replay_bytes(&again.digest(&[b"forged"])),
        None,
        "the record inside the refused one was read as one of the file"
    );
    assert_eq!(parse(&fs::read(pack_path(&again)).unwrap()).len(), 2);
}
