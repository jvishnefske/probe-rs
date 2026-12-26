//! Parses arbitrary bytes as an ELF file with DWARF debug information, the way
//! `probe-rs` reads the firmware image it is debugging.
//!
//! Oracle: parsing either fails with a `DebugError` or yields a `DebugInfo`
//! whose address lookups never panic.
#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use probe_rs_debug::DebugInfo;

fuzz_target!(|data: &[u8]| {
    let Ok(info) = DebugInfo::from_raw(data) else {
        return;
    };

    // Look up a few addresses: one taken from the input itself, plus the edges
    // of the address space, so the line-program and unit lookups get exercised.
    let from_input = data
        .get(..8)
        .and_then(|bytes| <[u8; 8]>::try_from(bytes).ok())
        .map(u64::from_le_bytes)
        .unwrap_or_default();
    for address in [from_input, 0, u64::from(u32::MAX), u64::MAX] {
        let _ = info.get_source_location(address);
    }
});
