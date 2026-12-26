Use async file I/O in `probe-rs read --output`, `cargo embed` and `target-gen arm`/`reformat` so file access no longer blocks the async runtime.
