//! `registry-index-form`, arm `key_git_blob`: the blob id git gives each file's bytes, computed in
//! the process from bytes already read. The files are read, and git asked for the first file's id
//! to check against, in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_index_form_world::{git_id_of_first, key_git_blob, ready, whole_git_blob};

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
            let git_first = git_id_of_first(w, &r);
        }
        run { let ids = key_git_blob(&r); }
        *output = whole_git_blob(w, &r, &ids, &git_first);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"key_git_blob\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where every file has an id, all differ, and the first is git's id of that file.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
