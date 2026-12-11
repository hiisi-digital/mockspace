//! `registry-index-form`, arm `parse`: every file's text carried into raw rows, the part a kept
//! record stands in for. The files are read in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_index_form_world::{parse_all, ready, whole_carried};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let (w, r) = ready(n); }
        run { let carried = parse_all(&r); }
        *output = whole_carried(w, &carried);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"parse\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the carried reads hold every row and refused nothing.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
