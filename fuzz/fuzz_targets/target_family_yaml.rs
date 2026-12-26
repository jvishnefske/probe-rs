//! Loads arbitrary text as a chip family description (the YAML target files that
//! users pass with `--chip-description-path` / `chip_descriptions`).
//!
//! Oracles:
//! - `Registry::add_target_family_from_yaml` returns `Ok` or `Err`, never panics.
//! - A family that deserializes survives the same postcard round trip that the
//!   build script uses to embed the built-in targets: encoding it, decoding it and
//!   encoding it again yields identical bytes.
#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use probe_rs::config::Registry;
use probe_rs_target::ChipFamily;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };

    let mut registry = Registry::new();
    let _ = registry.add_target_family_from_yaml(text);

    let Ok(family) = serde_yaml::from_str::<ChipFamily>(text) else {
        return;
    };

    let encoded =
        postcard::to_stdvec(&family).expect("a parsed ChipFamily must encode with postcard");
    let decoded: ChipFamily =
        postcard::from_bytes(&encoded).expect("an encoded ChipFamily must decode again");
    let reencoded =
        postcard::to_stdvec(&decoded).expect("a decoded ChipFamily must encode with postcard");
    assert_eq!(
        encoded, reencoded,
        "ChipFamily postcard round trip is not stable"
    );
});
