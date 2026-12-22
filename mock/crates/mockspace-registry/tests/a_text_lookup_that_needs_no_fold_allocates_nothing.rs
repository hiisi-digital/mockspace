//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A lookup in the registry text is made for every reference of every row, so one that needs no
//! fold, its kind already as the fold writes it, builds nothing: it reads the view as written. The
//! allocations are counted on the thread that asks, so the harness's own threads are not in the
//! count.

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use mockspace_registry::{Kinds, Layer, Origin, Registry, Table, TextView};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: every call is the system allocator's own, with the count of this thread beside it.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|c| c.set(c.get() + 1));
        // SAFETY: the caller's layout, handed on unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the pointer and layout of an allocation made above.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// How many allocations this thread makes while `f` runs.
fn allocations<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = ALLOCATIONS.with(Cell::get);
    let out = f();
    (out, ALLOCATIONS.with(Cell::get) - before)
}

const KINDS: &str =
    "[[registry.namespace]]\nkey = \"ikiuni-renderer\"\n\n[[registry.namespace]]\nkey = \"note\"\n";
const ROWS: &str = "[[ikiuni-renderer]]\nid = \"a_row\"\n\n[[note]]\nid = \"a\"\n";

fn view() -> TextView {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: "the kinds",
        text:  KINDS,
    }]);
    assert!(refused.is_empty(), "{refused:?}");
    let mut reg = Registry::new(kinds);
    reg.gather(&Origin::Own, &Table, "rows.toml", ROWS.as_bytes());
    let reg = reg.close();
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    TextView::of(&reg)
}

#[test]
fn a_lookup_of_a_kind_already_folded_allocates_nothing() {
    let view = view();
    let (found, n) = allocations(|| {
        (
            view.get("note::a").is_some(),
            view.get("ikiuni_renderer::a_row").is_some(),
            view.get("note::absent").is_none(),
            view.rows_of("note").len(),
            view.rows_of("ikiuni_renderer").len(),
            view.rows_of("absent").len(),
        )
    });
    assert_eq!(
        found,
        (true, true, true, 1, 1, 0),
        "the lookups found the rows"
    );
    assert_eq!(n, 0, "a lookup that needs no fold allocated");
}

/// The control: a kind written as declared needs the fold, finds the row and does allocate, so the
/// count above is counting.
#[test]
fn a_lookup_of_a_kind_that_needs_the_fold_finds_its_row_and_is_counted() {
    let view = view();
    let (found, n) = allocations(|| {
        (
            view.get("ikiuni-renderer::a_row").is_some(),
            view.rows_of("Ikiuni-Renderer").len(),
        )
    });
    assert_eq!(found, (true, 1));
    assert!(
        n > 0,
        "the counter saw nothing, so the test above proves nothing"
    );
}
