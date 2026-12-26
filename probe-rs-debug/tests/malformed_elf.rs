//! Regression tests for malformed ELF/DWARF inputs found by `fuzz/fuzz_targets/debug_info.rs`.

use probe_rs_debug::debug_info::DebugInfo;

/// A compilation unit whose `DW_AT_low_pc` plus its `DW_AT_high_pc` size overflows `u64`.
///
/// gimli before 0.34 added the two with `+`, which panics in builds with overflow checks
/// (and wraps in release builds), so looking up a source location in such an image
/// aborted the debugger.
#[test]
fn unit_range_size_overflow_does_not_panic() {
    let data = std::fs::read("tests/malformed/unit-size-overflow.o").unwrap();
    let debug_info = DebugInfo::from_raw(&data).unwrap();

    for address in [0, u64::from(u32::MAX), u64::MAX] {
        assert!(debug_info.get_source_location(address).is_none());
    }
}
