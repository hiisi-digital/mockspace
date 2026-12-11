//! `registry-index-form`, arm `key_tree`: the blob id of every file a tree names, by one listing of
//! the tree, as a store over a commit learns each file's key with no byte read. The tree is written
//! from the world's staged files, and git asked for the first file's id, in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_index_form_world::{git_id_of_first, key_tree, ready, tree_of, whole_tree};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup {
            let (w, r) = ready(n);
            let tree = tree_of(w);
            let git_first = git_id_of_first(w, &r);
        }
        run { let ids = key_tree(w, &tree); }
        *output = whole_tree(w, &r, &ids, &git_first);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"key_tree\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the tree names every file and the first file's id is git's id of it.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
