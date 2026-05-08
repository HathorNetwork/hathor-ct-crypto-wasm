//! Browser-compatible bindings for the Hathor confidential-transaction crypto.
//!
//! This module exposes the subset of primitives needed to *verify* shielded
//! commitments client-side (e.g. in the block explorer's "view tx unblinded"
//! path): given the cleartext value/token plus the value-blinding-factor
//! (and asset-blinding-factor for FullShielded), recompute the on-chain
//! Pedersen commitment and let JS compare bytes.
//!
//! Range-proof rewind, ECDH and surjection-proof creation are intentionally
//! out of scope here — anyone holding cleartext value/vbf/abf already has
//! the rewound output, so those operations are unnecessary on the browser
//! side and would only inflate the WASM artifact.
//!
//! Sibling crate `hathor-ct-crypto` ships the Node (NAPI) build with the
//! full primitive surface. Keep this file's API behaviorally identical
//! to the equivalent functions in
//! `hathor-ct-crypto/src/napi_bindings.rs` so a JS provider can choose
//! between them at runtime via the wallet-lib `IShieldedCryptoProvider`
//! interface without surface drift.

use secp256k1_zkp::{Generator, Tweak};
use wasm_bindgen::prelude::*;

use crate::error::HathorCtError;

fn to_js_err(e: HathorCtError) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn parse_tweak(bytes: &[u8]) -> Result<Tweak, JsValue> {
    if bytes.len() != 32 {
        return Err(JsValue::from_str("tweak must be 32 bytes"));
    }
    Tweak::from_slice(bytes).map_err(|e| JsValue::from_str(&e.to_string()))
}

fn parse_generator(bytes: &[u8]) -> Result<Generator, JsValue> {
    if bytes.len() != 33 {
        return Err(JsValue::from_str("generator must be 33 bytes"));
    }
    crate::generators::deserialize_generator(bytes).map_err(to_js_err)
}

fn parse_token_uid(bytes: &[u8]) -> Result<[u8; 32], JsValue> {
    if bytes.len() != 32 {
        return Err(JsValue::from_str("token_uid must be 32 bytes"));
    }
    bytes
        .try_into()
        .map_err(|_| JsValue::from_str("token_uid must be exactly 32 bytes"))
}

/// Derive the deterministic asset-tag generator (33-byte compressed point) for a token UID.
///
/// Used as the value-commitment generator for AmountShielded outputs (where
/// the token is public).
#[wasm_bindgen(js_name = deriveAssetTag)]
pub fn derive_asset_tag(token_uid: &[u8]) -> Result<Vec<u8>, JsValue> {
    let uid = parse_token_uid(token_uid)?;
    let tag = crate::generators::derive_asset_tag(&uid).map_err(to_js_err)?;
    Ok(tag.serialize().to_vec())
}

/// Return the HTR asset-tag generator (token_uid = [0; 32]).
#[wasm_bindgen(js_name = htrAssetTag)]
pub fn htr_asset_tag() -> Vec<u8> {
    crate::generators::htr_asset_tag().serialize().to_vec()
}

/// Derive the raw 32-byte Tag for a token UID. Used when constructing
/// blinded asset commitments for FullShielded outputs.
#[wasm_bindgen(js_name = deriveTag)]
pub fn derive_tag(token_uid: &[u8]) -> Result<Vec<u8>, JsValue> {
    let uid = parse_token_uid(token_uid)?;
    let tag = crate::generators::derive_tag(&uid).map_err(to_js_err)?;
    let bytes: [u8; 32] = tag.into();
    Ok(bytes.to_vec())
}

/// Build a blinded asset commitment (33-byte compressed point) from a raw
/// Tag and an asset blinding factor (`abf`). FullShielded value commitments
/// are computed against this generator instead of the unblinded asset tag.
#[wasm_bindgen(js_name = createAssetCommitment)]
pub fn create_asset_commitment(tag_bytes: &[u8], r_asset: &[u8]) -> Result<Vec<u8>, JsValue> {
    if tag_bytes.len() != 32 {
        return Err(JsValue::from_str("tag must be 32 bytes"));
    }
    let tag_arr: [u8; 32] = tag_bytes
        .try_into()
        .map_err(|_| JsValue::from_str("tag must be exactly 32 bytes"))?;
    let tag = secp256k1_zkp::Tag::from(tag_arr);
    let tweak = parse_tweak(r_asset)?;
    let commitment =
        crate::generators::create_asset_commitment(&tag, &tweak).map_err(to_js_err)?;
    Ok(commitment.serialize().to_vec())
}

/// Build a Pedersen commitment `C = amount * generator + blinding * G`.
///
/// `amount` is passed as a JS `BigInt` (which arrives as `u64` after
/// wasm-bindgen's BigInt→u64 conversion); blinding is a 32-byte `vbf`;
/// generator is a 33-byte compressed point (asset tag for AmountShielded
/// or asset commitment for FullShielded).
#[wasm_bindgen(js_name = createCommitment)]
pub fn create_commitment(
    amount: u64,
    blinding: &[u8],
    generator: &[u8],
) -> Result<Vec<u8>, JsValue> {
    let bf = parse_tweak(blinding)?;
    let gen = parse_generator(generator)?;
    let c = crate::pedersen::create_commitment(amount, &bf, &gen).map_err(to_js_err)?;
    Ok(c.serialize().to_vec())
}

/// Build a trivial (zero-blinding) Pedersen commitment `C = amount * generator`.
///
/// Mirrors the NAPI surface for completeness; not strictly needed by the
/// explorer's verify path but kept here so the two binding surfaces don't
/// diverge.
#[wasm_bindgen(js_name = createTrivialCommitment)]
pub fn create_trivial_commitment(amount: u64, generator: &[u8]) -> Result<Vec<u8>, JsValue> {
    let gen = parse_generator(generator)?;
    let c = crate::pedersen::create_trivial_commitment(amount, &gen).map_err(to_js_err)?;
    Ok(c.serialize().to_vec())
}
