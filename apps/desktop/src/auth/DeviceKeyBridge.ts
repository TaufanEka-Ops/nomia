export interface DeviceKeyDescriptor {
  device_id: string;
  public_key_ed25519_b64: string;
  fingerprint_sha256: string;
}

export interface SignedDeviceChallenge {
  device_id: string;
  public_key_ed25519_b64: string;
  signature_b64: string;
}

export interface DeviceKeyBridgeAdapter {
  getOrCreateDeviceKey(profile?: string): Promise<DeviceKeyDescriptor>;
  signChallenge(challenge: string, profile?: string): Promise<SignedDeviceChallenge>;
}

const TAURI_REQUIRED_ERROR =
  "Kunci perangkat Ed25519 OS Keyring hanya tersedia pada aplikasi desktop Tauri (__TAURI_INTERNALS__ tidak ditemukan).";

function hasTauriInternals(): boolean {
  if (typeof window === "undefined") return false;
  const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
  return Boolean(win.__TAURI_INTERNALS__);
}

function getVitestDeviceStub(): DeviceKeyDescriptor {
  return {
    device_id: "desktop-vitest-stub",
    public_key_ed25519_b64: "vitest-only-ed25519-stub",
    fingerprint_sha256: "0".repeat(64),
  };
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 1) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}

function bytesToHex(bytes: Uint8Array): string {
  return Array.from(bytes)
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

interface StoredBrowserDevKey {
  device_id: string;
  public_key_ed25519_b64: string;
  fingerprint_sha256: string;
  private_jwk: JsonWebKey;
  public_jwk: JsonWebKey;
}

async function getOrCreateBrowserDevKey(profile: string): Promise<StoredBrowserDevKey> {
  const storageKey = `countimo_dev_ed25519_${profile}`;
  const raw = typeof localStorage !== "undefined" ? localStorage.getItem(storageKey) : null;
  if (raw) {
    try {
      return JSON.parse(raw) as StoredBrowserDevKey;
    } catch {
      // Regenerate below if corrupted
    }
  }
  const pair = (await crypto.subtle.generateKey(
    { name: "Ed25519" },
    true,
    ["sign", "verify"],
  )) as CryptoKeyPair;
  const pubRaw = new Uint8Array(await crypto.subtle.exportKey("raw", pair.publicKey));
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", pubRaw));
  const fingerprint = bytesToHex(digest);
  const stored: StoredBrowserDevKey = {
    device_id: `web-${profile}-${fingerprint.slice(0, 12)}`,
    public_key_ed25519_b64: bytesToBase64(pubRaw),
    fingerprint_sha256: fingerprint,
    private_jwk: await crypto.subtle.exportKey("jwk", pair.privateKey),
    public_jwk: await crypto.subtle.exportKey("jwk", pair.publicKey),
  };
  if (typeof localStorage !== "undefined") {
    localStorage.setItem(storageKey, JSON.stringify(stored));
  }
  return stored;
}

async function signBrowserDevChallenge(
  challenge: string,
  profile: string,
): Promise<SignedDeviceChallenge> {
  const stored = await getOrCreateBrowserDevKey(profile);
  const privKey = await crypto.subtle.importKey(
    "jwk",
    stored.private_jwk,
    { name: "Ed25519" },
    false,
    ["sign"],
  );
  const sig = new Uint8Array(
    await crypto.subtle.sign(
      { name: "Ed25519" },
      privKey,
      new TextEncoder().encode(challenge),
    ),
  );
  return {
    device_id: stored.device_id,
    public_key_ed25519_b64: stored.public_key_ed25519_b64,
    signature_b64: bytesToBase64(sig),
  };
}

export function createDeviceKeyBridge(options?: {
  allowTestFallback?: boolean;
  allowDevWebCrypto?: boolean;
}): DeviceKeyBridgeAdapter {
  const allowFallback =
    options?.allowTestFallback ?? import.meta.env.MODE === "test";
  const allowDevWebCrypto =
    options?.allowDevWebCrypto ??
    (Boolean(import.meta.env.DEV) &&
      import.meta.env.MODE !== "test" &&
      options?.allowTestFallback === undefined);

  return {
    async getOrCreateDeviceKey(profile?: string): Promise<DeviceKeyDescriptor> {
      if (hasTauriInternals()) {
        const { invoke } = await import("@tauri-apps/api/core");
        return invoke<DeviceKeyDescriptor>("get_or_create_device_key", {
          profile: profile ?? null,
        });
      }
      if (allowFallback) {
        return getVitestDeviceStub();
      }
      if (allowDevWebCrypto && typeof crypto !== "undefined" && crypto.subtle) {
        const key = await getOrCreateBrowserDevKey(profile ?? "default");
        return {
          device_id: key.device_id,
          public_key_ed25519_b64: key.public_key_ed25519_b64,
          fingerprint_sha256: key.fingerprint_sha256,
        };
      }
      throw new Error(TAURI_REQUIRED_ERROR);
    },

    async signChallenge(challenge: string, profile?: string): Promise<SignedDeviceChallenge> {
      if (hasTauriInternals()) {
        const { invoke } = await import("@tauri-apps/api/core");
        return invoke<SignedDeviceChallenge>("sign_device_challenge", {
          challenge,
          profile: profile ?? null,
        });
      }
      if (allowFallback) {
        const desc = getVitestDeviceStub();
        return {
          device_id: desc.device_id,
          public_key_ed25519_b64: desc.public_key_ed25519_b64,
          signature_b64: `vitest-sig:${challenge}`,
        };
      }
      if (allowDevWebCrypto && typeof crypto !== "undefined" && crypto.subtle) {
        return signBrowserDevChallenge(challenge, profile ?? "default");
      }
      throw new Error(TAURI_REQUIRED_ERROR);
    },
  };
}

export const defaultDeviceKeyBridge: DeviceKeyBridgeAdapter = createDeviceKeyBridge();
