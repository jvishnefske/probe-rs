//! Parses arbitrary text as a probe selector (`VID:PID[:SERIAL]`, as given to
//! `--probe`).
//!
//! Oracle: a selector that parses prints to text that parses back to the same
//! selector.
#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use probe_rs::probe::DebugProbeSelector;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(selector) = text.parse::<DebugProbeSelector>() else {
        return;
    };

    let printed = selector.to_string();
    let reparsed: DebugProbeSelector = printed
        .parse()
        .expect("a printed DebugProbeSelector must parse again");
    assert_eq!(selector, reparsed, "selector round trip changed the value");
});
