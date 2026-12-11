//! `registry-index-form`, arm `decode_json`: every source's record of raw rows decoded from JSON.
//! The records are encoded in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_index_form_world::{decode_json, decoded_whole, encode_json, ready};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup {
            let (_w, r) = ready(n);
            let records = encode_json(&r);
        }
        run { let decoded = decode_json(&records); }
        *output = decoded_whole(&r, &decoded);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"decode_json\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the decoded records are the carried reads, row for row.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
