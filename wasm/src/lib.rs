//! WebAssembly build of `ricemath-datelogic` for JavaScript and TypeScript.
//!
//! The module exports every function of the C library (`capi/`) and two memory helpers. The
//! package in `wasm/js/` calls them and has no date logic of its own. The module reads no clock,
//! no file and no environment: the caller gives the present time.
#![allow(clippy::missing_safety_doc)]

pub use ricemath_datelogic_capi::*;

/// Gives `size` bytes of memory to the caller (8-byte aligned). Free it with [`rm_wasm_free`] and
/// the same size. A size of 0 gives a valid pointer that must not be written.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(size: usize) -> *mut u64 {
    let words = size.div_ceil(8).max(1);
    let mut block = vec![0u64; words].into_boxed_slice();
    let pointer = block.as_mut_ptr();
    std::mem::forget(block);
    pointer
}

/// Gives back memory of [`rm_wasm_alloc`]. `size` is the size given to `rm_wasm_alloc`.
///
/// # Safety
/// `pointer` must come from `rm_wasm_alloc` with the same `size` and must not be freed twice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_free(pointer: *mut u64, size: usize) {
    if pointer.is_null() {
        return;
    }
    let words = size.div_ceil(8).max(1);
    // SAFETY: the caller guarantees pointer and size come from `rm_wasm_alloc`.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, words)) });
}
