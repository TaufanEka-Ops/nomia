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

export function createDeviceKeyBridge(options?: {
  allowTestFallback?: boolean;
}): DeviceKeyBridgeAdapter {
  const allowFallback =
    options?.allowTestFallback ?? import.meta.env.MODE === "test";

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
      throw new Error(TAURI_REQUIRED_ERROR);
    },
  };
}

export const defaultDeviceKeyBridge: DeviceKeyBridgeAdapter = createDeviceKeyBridge();
