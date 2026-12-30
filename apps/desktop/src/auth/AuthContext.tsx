import React, { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import {
  apiClient,
  clearApiSession,
  configureApiSession,
  type BootstrapResponse,
  type BootstrapStatus,
  type LoginResponse,
} from "../engine/apiClient";
import type { AuthSessionState } from "../engine/contracts";
import { defaultDeviceKeyBridge, type DeviceKeyBridgeAdapter } from "./DeviceKeyBridge";

interface AuthContextValue {
  session: AuthSessionState;
  bootstrapStatus: BootstrapStatus | null;
  deviceBridge: DeviceKeyBridgeAdapter;
  refreshBootstrapStatus: () => Promise<BootstrapStatus>;
  login: (params: {
    username: string;
    password: string;
    totpCode?: string;
    recoveryCode?: string;
    deviceName?: string;
  }) => Promise<LoginResponse>;
  registerWithCode: (params: {
    registrationCode: string;
    username: string;
    password: string;
    deviceName: string;
  }) => Promise<LoginResponse>;
  bootstrapTier0: (params: {
    setupToken: string;
    username: string;
    password: string;
    securityPin?: string;
    totpCode?: string;
    totpSecretB32?: string;
    deviceName: string;
    holdSession?: boolean;
  }) => Promise<BootstrapResponse>;
  commitPendingBootstrap?: () => void;
  logout: () => Promise<void>;
}

const AuthContext = createContext<AuthContextValue | null>(null);

const DEVICE_PROFILE_STORAGE_KEY = "countimo.device_key_profile";
const MACHINE_ROLE_STORAGE_KEY = "countimo.machine_role";

export type MachineRole = "server" | "client";

export function getStoredMachineRole(): MachineRole | null {
  try {
    if (typeof window !== "undefined" && window.localStorage) {
      const val = window.localStorage.getItem(MACHINE_ROLE_STORAGE_KEY);
      if (val === "server" || val === "client") return val;
    }
  } catch {
    // Abaikan bila localStorage tidak tersedia
  }
  return null;
}

export function setStoredMachineRole(role: MachineRole | null): void {
  try {
    if (typeof window !== "undefined" && window.localStorage) {
      if (role === null) {
        window.localStorage.removeItem(MACHINE_ROLE_STORAGE_KEY);
      } else {
        window.localStorage.setItem(MACHINE_ROLE_STORAGE_KEY, role);
      }
    }
  } catch {
    // Abaikan bila localStorage tidak tersedia
  }
}

export function getStoredDeviceProfile(): "server" | "client" | null {
  try {
    if (typeof window !== "undefined" && window.localStorage) {
      const val = window.localStorage.getItem(DEVICE_PROFILE_STORAGE_KEY);
      if (val === "server" || val === "client") return val;
    }
  } catch {
    // Abaikan bila localStorage tidak tersedia
  }
  return null;
}

function setStoredDeviceProfile(profile: "server" | "client"): void {
  try {
    if (typeof window !== "undefined" && window.localStorage) {
      window.localStorage.setItem(DEVICE_PROFILE_STORAGE_KEY, profile);
    }
  } catch {
    // Abaikan bila localStorage tidak tersedia
  }
}

export function AuthProvider({
  children,
  deviceBridge = defaultDeviceKeyBridge,
  initialStatus,
}: {
  children: React.ReactNode;
  deviceBridge?: DeviceKeyBridgeAdapter;
  initialStatus?: AuthSessionState;
}) {
  const [session, setSession] = useState<AuthSessionState>(
    initialStatus ?? {
      status: "unauthenticated",
      principal: null,
      access_token: null,
      expires_at: null,
    },
  );
  const [bootstrapStatus, setBootstrapStatus] = useState<BootstrapStatus | null>(null);
  const pendingBootstrapRef = useRef<BootstrapResponse | null>(null);

  const applyLoginResponse = useCallback((resp: LoginResponse) => {
    const expiresAt = new Date(
      Date.now() + resp.tokens.expires_in_seconds * 1000,
    ).toISOString();
    configureApiSession({
      accessToken: resp.tokens.access_token,
      refreshToken: resp.tokens.refresh_token,
    });
    setSession({
      status: "authenticated",
      principal: resp.principal,
      access_token: resp.tokens.access_token,
      expires_at: expiresAt,
    });
  }, []);

  useEffect(() => {
    configureApiSession({
      onTokensRefreshed: applyLoginResponse,
      onUnauthorizedExpired: () => {
        setSession({
          status: "unauthenticated",
          principal: null,
          access_token: null,
          expires_at: null,
        });
      },
    });
  }, [applyLoginResponse]);

  const refreshBootstrapStatus = useCallback(async () => {
    const status = await apiClient.auth.bootstrapStatus();
    setBootstrapStatus(status);
    if (!status.locked) {
      setSession((prev) =>
        prev.status === "authenticated"
          ? prev
          : { ...prev, status: "bootstrap_required" },
      );
    }
    return status;
  }, []);

  const login = useCallback(
    async (params: {
      username: string;
      password: string;
      totpCode?: string;
      recoveryCode?: string;
      deviceName?: string;
    }) => {
      // Gunakan profil key yang sama dengan saat bootstrap/registrasi perangkat ini
      // agar pencabutan sesi perangkat di Admin Server tidak bisa dilewati saat login ulang.
      const profile: "server" | "client" =
        params.username.trim().toLowerCase() === "admin_server"
          ? "server"
          : (getStoredDeviceProfile() ?? "client");
      const dev = await deviceBridge.getOrCreateDeviceKey(profile);
      const challenge = `countimo-login:${params.username}:${dev.device_id}`;
      const signed = await deviceBridge.signChallenge(challenge, profile);
      const resp = await apiClient.auth.login({
        username: params.username,
        password: params.password,
        totp_code: params.totpCode?.trim() || null,
        recovery_code: params.recoveryCode?.trim() || null,
        device_id: signed.device_id,
        device_signature_b64: signed.signature_b64,
        challenge,
        device_name: params.deviceName ?? "Desktop Nomia",
        device_public_key_ed25519_b64: signed.public_key_ed25519_b64,
      });
      applyLoginResponse(resp);
      return resp;
    },
    [deviceBridge, applyLoginResponse],
  );

  const registerWithCode = useCallback(
    async (params: {
      registrationCode: string;
      username: string;
      password: string;
      deviceName: string;
    }) => {
      const codeNorm = params.registrationCode.trim().toUpperCase();
      const dev = await deviceBridge.getOrCreateDeviceKey("client");
      const challenge = `countimo-register:${codeNorm}:${dev.device_id}`;
      const signed = await deviceBridge.signChallenge(challenge, "client");
      const resp = await apiClient.auth.registerWithCode({
        registration_code: codeNorm,
        username: params.username.trim(),
        password: params.password,
        device_name: params.deviceName.trim() || "PC Klien Nomia",
        device_id: signed.device_id,
        device_public_key_ed25519_b64: signed.public_key_ed25519_b64,
        device_signature_b64: signed.signature_b64,
        challenge,
      });
      setStoredDeviceProfile("client");
      applyLoginResponse(resp);
      return resp;
    },
    [deviceBridge, applyLoginResponse],
  );

  const bootstrapTier0 = useCallback(
    async (params: {
      setupToken: string;
      username: string;
      password: string;
      securityPin?: string;
      totpCode?: string;
      totpSecretB32?: string;
      deviceName: string;
      holdSession?: boolean;
    }) => {
      const dev = await deviceBridge.getOrCreateDeviceKey("server");
      const resp = await apiClient.auth.bootstrap({
        setup_token: params.setupToken,
        username: params.username,
        password: params.password,
        security_pin: params.securityPin?.trim() || undefined,
        totp_code: params.totpCode?.trim() || undefined,
        totp_secret_b32: params.totpSecretB32?.trim() || undefined,
        device_name: params.deviceName,
        device_public_key_ed25519_b64: dev.public_key_ed25519_b64,
        device_id: dev.device_id,
      });
      setStoredDeviceProfile("server");
      setStoredMachineRole("server");
      if (params.holdSession) {
        pendingBootstrapRef.current = resp;
      } else {
        applyLoginResponse(resp);
      }
      setBootstrapStatus((prev) =>
        prev ? { ...prev, locked: true, tier0_exists: true } : prev,
      );
      return resp;
    },
    [deviceBridge, applyLoginResponse],
  );

  const commitPendingBootstrap = useCallback(() => {
    const resp = pendingBootstrapRef.current;
    if (!resp) return;
    pendingBootstrapRef.current = null;
    applyLoginResponse(resp);
  }, [applyLoginResponse]);

  const logout = useCallback(async () => {
    try {
      await apiClient.auth.logout();
    } finally {
      clearApiSession();
      setSession({
        status: "unauthenticated",
        principal: null,
        access_token: null,
        expires_at: null,
      });
    }
  }, []);

  const value = useMemo<AuthContextValue>(
    () => ({
      session,
      bootstrapStatus,
      deviceBridge,
      refreshBootstrapStatus,
      login,
      registerWithCode,
      bootstrapTier0,
      commitPendingBootstrap,
      logout,
    }),
    [
      session,
      bootstrapStatus,
      deviceBridge,
      refreshBootstrapStatus,
      login,
      registerWithCode,
      bootstrapTier0,
      commitPendingBootstrap,
      logout,
    ],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useOptionalAuth(): AuthContextValue | null {
  return useContext(AuthContext);
}

export function useAuth(): AuthContextValue {
  const ctx = useContext(AuthContext);
  if (!ctx) {
    throw new Error("useAuth harus dipanggil di dalam AuthProvider");
  }
  return ctx;
}
