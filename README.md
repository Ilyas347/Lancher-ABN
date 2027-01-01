# StillMotion Studio

An early-stage Rust project exploring accessible motion capture and animation tools for independent creators and low-end computers.

## Current status

This repository is a small source-code foundation, not a complete animation suite. It contains confidence-weighted point smoothing, a fixed-length bone constraint, a synthetic command-line demonstration, and unit tests. It does not currently contain a camera pipeline, AI inference, a 3D editor or Blender integration. These are roadmap goals. The original private StillMotion AI application is not included.

## Getting started

Install stable Rust from https://rustup.rs/ and run:

```sh
cargo run
cargo test
```

The example uses synthetic coordinates, not recorded human motion. Build and test results have not yet been verified in the authoring environment.

## Project goals

- Local, privacy-conscious video-to-motion processing.
- Confidence-aware skeletal reconstruction and selective tracking.
- Editable animation export and Blender interoperability.
- Lightweight operation on affordable hardware.

See [ROADMAP.md](ROADMAP.md) for planned work and [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidance.

No adoption or download statistics are claimed. The project is at the initial development stage.

## License

MIT for the original source in this repository. Future third-party code and models will require separate license review.
