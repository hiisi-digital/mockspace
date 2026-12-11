//! `registry-index-form`, arm `key_sha256`: the SHA-256 of each file's bytes, the digest the store
//! of saved verdicts already makes, computed from bytes already read in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_index_form_world::{key_sha256, ready, whole_sha256};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let (w, r) = ready(n); }
        run { let ids = key_sha256(&r); }
        *output = whole_sha256(w, &ids);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"key_sha256\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where every file has a digest and all differ.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
