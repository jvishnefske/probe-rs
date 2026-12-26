# Fuzzing probe-rs

[cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) (libFuzzer) targets for the
parsers that read user-supplied files and arguments.

| Target | Entry point | Oracle |
| --- | --- | --- |
| `debug_info` | `probe_rs_debug::DebugInfo::from_raw` (ELF + DWARF of the firmware being debugged) | no panic; address lookups on a parsed image never panic |
| `target_family_yaml` | `Registry::add_target_family_from_yaml` and `ChipFamily` deserialization (chip description YAML) | no panic; a parsed family survives the postcard round trip that `probe-rs/build.rs` uses to embed the built-in targets, byte for byte |
| `probe_selector` | `DebugProbeSelector::from_str` (`--probe VID:PID[:SERIAL]`) | a parsed selector prints to text that parses back to the same selector |

Seed inputs live in `corpus/<target>/`: small ELF objects with DWARF for Arm, RISC-V and
x86-64 plus two ESP core dumps, a few of the smaller target YAML files from
`probe-rs/targets/`, and typical probe selectors.

## Running locally

```sh
sudo apt-get install -y libudev-dev        # needed by the probe-rs USB backends
rustup toolchain install nightly --profile minimal
cargo +nightly install cargo-fuzz --locked

cd fuzz
# Write new inputs to a scratch directory so the checked-in seeds stay small.
mkdir -p corpus-ci/debug_info
cargo +nightly fuzz run debug_info corpus-ci/debug_info corpus/debug_info -- -max_total_time=60
```

A crash is written to `fuzz/artifacts/<target>/`; reproduce it with
`cargo +nightly fuzz run <target> fuzz/artifacts/<target>/<file>`.

`fuzz/` is its own Cargo workspace (and has its own `Cargo.lock`), so it never
joins the main build.

## CI

`.github/workflows/fuzz.yml` runs every target for 60 s on pull requests and pushes
to `master`, and for 10 minutes in a daily scheduled run (or as long as
`workflow_dispatch` asks). The scheduled corpus is kept in the Actions cache, and
crash artifacts are uploaded when a run fails.
