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

const FALLBACK_STORAGE_KEY = "countimo.browser_fallback_device_key_v1";

function getFallbackDevice(): DeviceKeyDescriptor {
  if (typeof window !== "undefined" && window.localStorage) {
    const raw = window.localStorage.getItem(FALLBACK_STORAGE_KEY);
    if (raw) {
      try {
        return JSON.parse(raw) as DeviceKeyDescriptor;
      } catch {
        // regenerate below
      }
    }
  }
  const desc: DeviceKeyDescriptor = {
    device_id: "desktop-browser-fallback",
    public_key_ed25519_b64: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    fingerprint_sha256: "0".repeat(64),
  };
  if (typeof window !== "undefined" && window.localStorage) {
    window.localStorage.setItem(FALLBACK_STORAGE_KEY, JSON.stringify(desc));
  }
  return desc;
}

export const defaultDeviceKeyBridge: DeviceKeyBridgeAdapter = {
  async getOrCreateDeviceKey(profile?: string): Promise<DeviceKeyDescriptor> {
    const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
    if (win.__TAURI_INTERNALS__) {
      const { invoke } = await import("@tauri-apps/api/core");
      return invoke<DeviceKeyDescriptor>("get_or_create_device_key", {
        profile: profile ?? null,
      });
    }
    return getFallbackDevice();
  },

  async signChallenge(challenge: string, profile?: string): Promise<SignedDeviceChallenge> {
    const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
    if (win.__TAURI_INTERNALS__) {
      const { invoke } = await import("@tauri-apps/api/core");
      return invoke<SignedDeviceChallenge>("sign_device_challenge", {
        challenge,
        profile: profile ?? null,
      });
    }
    const desc = getFallbackDevice();
    return {
      device_id: desc.device_id,
      public_key_ed25519_b64: desc.public_key_ed25519_b64,
      signature_b64: btoa(challenge).slice(0, 64),
    };
  },
};
