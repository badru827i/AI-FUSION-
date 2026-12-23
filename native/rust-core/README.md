# AI-FUSION Rust Core

This is the first isolated Rust foundation for the Android application.

## Scope in this milestone

- Model metadata registry (ONNX, GGUF, TFLite identifiers)
- Deterministic model selection
- Cooperative task cancellation
- Release profile suitable for Android native builds

## Build and test on a host

Install Rust stable, then run:

```sh
cd native/rust-core
cargo fmt --check
cargo test
cargo build --release
```

## Android integration status

The crate emits both `rlib` and `cdylib`, but Android ABI packaging and JNI bindings are not wired yet. The next milestone adds cargo-ndk targets, ABI filters, JNI entry points, and a Kotlin bridge. Inference remains delegated to the existing ONNX Runtime / LiteRT / llama.cpp adapters; this crate does not claim to execute models yet.

No model files, credentials, or user data belong in this directory.
