//! Browser-compatible (wasm-bindgen) build of the Hathor confidential-transaction crypto.
//!
//! Verifier-only: exposes the subset of primitives needed to recompute
//! shielded-output Pedersen commitments client-side (e.g. in the block
//! explorer's "view tx unblinded" path). Range-proof rewind, ECDH and
//! surjection-proof creation are intentionally not exported — anyone
//! holding cleartext value/vbf/abf already has the rewound output, so
//! those operations are unnecessary on the browser side and would only
//! inflate the WASM artifact.
//!
//! The Node-side counterpart (full surface, NAPI bindings) lives in
//! the `hathor-ct-crypto` repo; the two share their crypto core
//! conceptually but the source files are duplicated here so the WASM
//! crate can be published, audited and built independently.

pub mod error;
pub mod generators;
pub mod pedersen;
pub mod types;

pub mod wasm_bindings;

pub use error::{HathorCtError, Result};
pub use types::*;
