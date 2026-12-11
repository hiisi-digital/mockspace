//! What a splice holds: the rules of its ranges, one assertion for each sentence of them.

use super::{Span, Splice, SpliceError, conflict};

const BASE: &[u8] = b"0123456789";

fn splice() -> Splice {
    Splice::new("f", BASE)
}

const fn span(start: usize, end: usize) -> Span {
    Span {
        start,
        end,
    }
}

fn text(splice: Splice) -> String {
    String::from_utf8(splice.bytes()).unwrap()
}

// Mutation: refuse ranges that only touch, or let ranges that overlap through, or find an overlap
// only with the range next to it.
#[test]
fn touching_ranges_are_allowed_and_overlapping_ones_are_refused() {
    let touching = splice()
        .replace(0, 3, "A")
        .unwrap()
        .replace(3, 6, "B")
        .unwrap();
    assert_eq!(text(touching), "AB6789");
    assert_eq!(
        splice()
            .replace(0, 4, "A")
            .unwrap()
            .replace(3, 6, "B")
            .map(|_| ()),
        Err(SpliceError::Overlaps {
            range: span(3, 6),
            with:  span(0, 4),
        })
    );
    assert_eq!(
        splice()
            .replace(3, 6, "B")
            .unwrap()
            .replace(0, 4, "A")
            .map(|_| ()),
        Err(SpliceError::Overlaps {
            range: span(0, 4),
            with:  span(3, 6),
        })
    );
    assert_eq!(
        splice()
            .replace(2, 5, "A")
            .unwrap()
            .replace(2, 5, "B")
            .map(|_| ()),
        Err(SpliceError::Overlaps {
            range: span(2, 5),
            with:  span(2, 5),
        }),
        "the same span twice"
    );
    assert_eq!(
        splice()
            .replace(0, 8, "A")
            .unwrap()
            .replace(2, 4, "B")
            .map(|_| ()),
        Err(SpliceError::Overlaps {
            range: span(2, 4),
            with:  span(0, 8),
        }),
        "a range inside another"
    );
    let chain = splice()
        .replace(0, 2, "")
        .unwrap()
        .replace(4, 6, "")
        .unwrap()
        .replace(8, 10, "")
        .unwrap();
    assert!(
        matches!(
            chain.clone().replace(1, 9, "x"),
            Err(SpliceError::Overlaps { .. })
        ),
        "a range over several, refused"
    );
    assert!(
        chain.replace(2, 4, "x").is_ok(),
        "and one between them, allowed"
    );
}

// Mutation: let two inserts at one position through, or refuse two at different positions.
#[test]
fn two_inserts_at_one_position_are_refused() {
    for at in [0, 3, 10] {
        assert_eq!(
            splice()
                .insert(at, "a")
                .unwrap()
                .insert(at, "b")
                .map(|_| ()),
            Err(SpliceError::TwoInsertsAt {
                at
            }),
            "at {at}"
        );
    }
    let two = splice().insert(3, "a").unwrap().insert(4, "b").unwrap();
    assert_eq!(text(two), "012a3b456789");
}

// Mutation: refuse an insert that touches a range, or let it land on the wrong side of it.
#[test]
fn an_insert_at_either_end_of_a_range_is_allowed() {
    let range_first = splice()
        .replace(3, 6, "X")
        .unwrap()
        .insert(3, "<")
        .unwrap()
        .insert(6, ">")
        .unwrap();
    assert_eq!(text(range_first), "012<X>6789");
    let inserts_first = splice()
        .insert(6, ">")
        .unwrap()
        .insert(3, "<")
        .unwrap()
        .replace(3, 6, "X")
        .unwrap();
    assert_eq!(text(inserts_first), "012<X>6789");
}

// Mutation: allow an insert inside a range, or only when the range is added after it.
#[test]
fn an_insert_inside_a_range_is_refused() {
    for at in [4, 5] {
        assert_eq!(
            splice()
                .replace(3, 6, "X")
                .unwrap()
                .insert(at, "i")
                .map(|_| ()),
            Err(SpliceError::InsertInside {
                at,
                range: span(3, 6),
            }),
            "the range first, the insert at {at}"
        );
        assert_eq!(
            splice()
                .insert(at, "i")
                .unwrap()
                .replace(3, 6, "X")
                .map(|_| ()),
            Err(SpliceError::InsertInside {
                at,
                range: span(3, 6),
            }),
            "the insert at {at} first, the range"
        );
    }
}

fn permutations(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for (i, first) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, *first);
            out.push(tail);
        }
    }
    out
}

// Mutation: apply the ranges in the order they were given, or put the insert at a range's start
// after the range's replacement.
#[test]
fn ranges_given_in_any_order_give_the_same_bytes() {
    // an insert at a range's start, the range, an insert at its end, and a delete
    let ranges: [(usize, usize, &str); 4] = [(2, 2, "<"), (2, 4, "X"), (4, 4, ">"), (6, 8, "")];
    let orders = permutations(&[0, 1, 2, 3]);
    assert_eq!(orders.len(), 24);
    for order in orders {
        let mut built = splice();
        for i in &order {
            let (start, end, with) = ranges[*i];
            built = built.replace(start, end, with).unwrap();
        }
        assert_eq!(text(built), "01<X>4589", "given in the order {order:?}");
    }
}

// Mutation: leave the bounds unchecked, or read the length of the bytes as one more or less.
#[test]
fn a_range_out_of_bounds_or_reversed_is_refused_naming_it() {
    assert_eq!(
        splice().replace(8, 11, "x").map(|_| ()),
        Err(SpliceError::PastTheEnd {
            range: span(8, 11),
            len:   10,
        })
    );
    assert_eq!(
        splice().replace(11, 12, "x").map(|_| ()),
        Err(SpliceError::PastTheEnd {
            range: span(11, 12),
            len:   10,
        })
    );
    assert_eq!(
        splice().insert(11, "x").map(|_| ()),
        Err(SpliceError::PastTheEnd {
            range: span(11, 11),
            len:   10,
        })
    );
    assert_eq!(
        splice().replace(5, 3, "x").map(|_| ()),
        Err(SpliceError::Reversed {
            range: span(5, 3),
        })
    );
    assert!(splice().replace(0, 10, "all").is_ok(), "the whole file");
    assert!(splice().insert(10, "end").is_ok(), "an insert at the end");
    assert!(Splice::new("f", "").insert(0, "x").is_ok(), "an empty file");
    assert_eq!(
        splice()
            .replace(2, 3, "x")
            .unwrap()
            .replace(11, 12, "y")
            .map(|_| ()),
        Err(SpliceError::PastTheEnd {
            range: span(11, 12),
            len:   10,
        }),
        "a range past the end is refused after a range that was accepted"
    );
}

// Mutation: drop the bytes after the last range, or the bytes before the first.
#[test]
fn a_splice_with_no_ranges_gives_its_base_bytes() {
    assert!(splice().is_empty());
    assert_eq!(splice().bytes(), BASE);
    let binary: Vec<u8> = (0 ..= 255).collect();
    assert_eq!(Splice::new("f", binary.clone()).bytes(), binary);
    assert_eq!(Splice::new("f", "").bytes(), b"");
    assert_eq!(splice().path(), "f");
    assert_eq!(splice().base(), BASE);
}

// Mutation: read a range as inclusive of its end, or cut the bytes as text.
#[test]
fn a_delete_and_an_insert_give_the_bytes_a_hand_edit_gives() {
    let hello = Splice::new("f", "hello world")
        .replace(5, 11, "")
        .unwrap()
        .insert(5, "!")
        .unwrap();
    assert_eq!(text(hello), "hello!");
    let binary = Splice::new("f", vec![0, 1, 2, 255, 254, 0])
        .replace(1, 3, vec![9, 9, 9])
        .unwrap()
        .insert(6, vec![7])
        .unwrap()
        .replace(0, 0, vec![8])
        .unwrap();
    assert_eq!(binary.bytes(), [8, 0, 9, 9, 9, 255, 254, 0, 7]);
    // a range that cuts a character in two is written as given: the splice knows no text
    let cut = Splice::new("f", "é").replace(1, 2, "x").unwrap();
    assert_eq!(cut.bytes(), [0xC3, b'x']);
}

// Mutation: look only at the range next to a new one, or stop looking early.
#[test]
fn adding_refuses_exactly_where_two_ranges_conflict() {
    // every span in 0 ..= 4, and every sequence of up to three of them
    let spans: Vec<Span> = (0 ..= 4)
        .flat_map(|s| (s ..= 4).map(move |e| span(s, e)))
        .collect();
    let mut sequences: Vec<Vec<Span>> = vec![Vec::new()];
    let mut level: Vec<Vec<Span>> = vec![Vec::new()];
    for _ in 0 .. 3 {
        let mut longer = Vec::new();
        for shorter in &level {
            for next in &spans {
                let mut more = shorter.clone();
                more.push(*next);
                longer.push(more);
            }
        }
        sequences.extend(longer.iter().cloned());
        level = longer;
    }
    let base = vec![b'x'; 4];
    let mut checked = 0;
    for sequence in sequences {
        let mut built = Splice::new("f", base.clone());
        let mut refused = None;
        for (i, next) in sequence.iter().enumerate() {
            match built.clone().replace(next.start, next.end, "r") {
                Ok(more) => built = more,
                Err(e) => {
                    refused = Some((i, e));
                    break;
                },
            }
        }
        let first_conflict = (0 .. sequence.len()).find(|i| {
            sequence[.. *i]
                .iter()
                .any(|old| conflict(sequence[*i], *old).is_some())
        });
        assert_eq!(
            refused.map(|(i, _)| i),
            first_conflict,
            "{sequence:?}: refused where no earlier range conflicts, or not where one does"
        );
        checked += 1;
    }
    assert!(checked > 3000, "{checked}");
}
