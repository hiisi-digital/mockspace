//! `registry-index-form`, arm `key_stat`: each file's length and modification time asked of the
//! filesystem, with no byte read, as a key checked by a file's state on the disk would ask them.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_index_form_world::{key_stat, ready, whole_stat};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let (w, r) = ready(n); }
        run { let stats = key_stat(&r); }
        *output = whole_stat(w, &stats);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"key_stat\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where every file was stated and the lengths sum to the world's bytes.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
