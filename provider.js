/**
 * Wallet-lib shielded crypto provider, backed by this package's WASM bindings.
 *
 * Conforms structurally to `IShieldedCryptoProvider` from `@hathor/wallet-lib`.
 * Verifier-only surface — non-verify methods (RNG, output creation, range-proof
 * rewind, ECDH, surjection-proof creation) throw. Browser environments are an
 * attack-surface explosion for key handling, so this provider is the policy
 * floor; signing / rewinding paths go through `@hathor/ct-crypto-node` instead.
 *
 * Usage:
 *
 *   import { createBrowserShieldedCryptoProvider } from '@hathor/ct-crypto-wasm/provider';
 *   const provider = await createBrowserShieldedCryptoProvider();
 *   wallet.setShieldedCryptoProvider(provider);
 *
 * The factory is async because wasm-pack `--target web` ships a default-export
 * init that fetches and instantiates the `.wasm` artifact — callers must
 * `await` it before use.
 */
import * as wasm from './hathor_ct_crypto_wasm.js';

export async function createBrowserShieldedCryptoProvider() {
  // Initialize the WASM module. wasm-pack `--target web` requires calling
  // the default-exported init once before any other function is used; it
  // fetches the `.wasm` over HTTP and instantiates it.
  if (typeof wasm.default === 'function') {
    await wasm.default();
  }

  // Async-throwing factory: callers awaiting the method get a rejected
  // Promise rather than a synchronous throw, matching wallet-lib's
  // uniformly-Promise-typed interface.
  const unsupported = name => async () => {
    throw new Error(
      `${name} is not supported by the browser shielded crypto provider — ` +
        'this provider only exposes the verifier-only commitment surface. ' +
        'Use @hathor/ct-crypto-node for signing / rewinding.'
    );
  };

  return {
    generateRandomBlindingFactor: unsupported('generateRandomBlindingFactor'),
    createAmountShieldedOutput: unsupported('createAmountShieldedOutput'),
    createShieldedOutputWithBothBlindings: unsupported('createShieldedOutputWithBothBlindings'),
    rewindAmountShieldedOutput: unsupported('rewindAmountShieldedOutput'),
    rewindFullShieldedOutput: unsupported('rewindFullShieldedOutput'),
    computeBalancingBlindingFactor: unsupported('computeBalancingBlindingFactor'),
    createSurjectionProof: unsupported('createSurjectionProof'),
    deriveEcdhSharedSecret: unsupported('deriveEcdhSharedSecret'),

    async deriveTag(tokenUid) {
      // wasm-bindgen serializes Vec<u8> as Uint8Array; coerce to Buffer
      // so the rest of wallet-lib (which uses Buffer everywhere) sees a
      // uniform shape.
      return Buffer.from(wasm.deriveTag(tokenUid));
    },

    async createAssetCommitment(tag, blindingFactor) {
      return Buffer.from(wasm.createAssetCommitment(tag, blindingFactor));
    },

    async openAmountShieldedCommitment(value, vbf, tokenUid) {
      // AmountShielded: token is public, so the value commitment uses
      // the unblinded asset tag as its generator. Compose the verify
      // primitive from the same building blocks the Node provider uses,
      // so the two stay in sync without a dedicated open* export.
      const generator = wasm.deriveAssetTag(tokenUid);
      return Buffer.from(wasm.createCommitment(value, vbf, generator));
    },

    async openFullShieldedCommitment(value, vbf, tokenUid, abf) {
      // FullShielded: token is hidden, so the asset is committed first
      // (`Tag * G + abf * H`) and the value commitment uses that blinded
      // asset commitment as its generator.
      const tag = wasm.deriveTag(tokenUid);
      const assetCommitment = wasm.createAssetCommitment(tag, abf);
      const valueCommitment = wasm.createCommitment(value, vbf, assetCommitment);
      return {
        valueCommitment: Buffer.from(valueCommitment),
        assetCommitment: Buffer.from(assetCommitment),
      };
    },
  };
}
