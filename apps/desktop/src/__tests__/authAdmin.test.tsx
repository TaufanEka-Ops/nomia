import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AdminServerConsole } from "../admin-server/AdminServerConsole";
import { AuthProvider, BootstrapWizard, LoginView, SetupRoleWizard, createDeviceKeyBridge } from "../auth";
import {
  apiClient,
  clearApiSession,
  normalizeServerBaseUrl,
  setConfiguredServerUrl,
} from "../engine/apiClient";
import { ThemeProvider } from "../theme/ThemeProvider";

describe("Sub-Milestone 1A Auth, Device Key, & Admin Server Console (S1A-4)", () => {
  beforeEach(() => {
    clearApiSession();
    setConfiguredServerUrl("");
    vi.restoreAllMocks();
  });

  it("attaches Bearer token and automatically refreshes on 401 before retrying", async () => {
    const fetchMock = vi
      .fn()
      // 1. Server-issued auth challenge
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            challenge: "nomia-login:test-nonce",
            purpose: "login",
            expires_in_seconds: 60,
          }),
          { status: 200 },
        ),
      )
      // 2. Login response
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            principal: {
              auth_account_id: "acc-1",
              user_id: "budi",
              username: "budi",
              tier: "tier3_staff",
              device_id: "dev-1",
              session_id: "sess-1",
              roles: ["Sales User"],
              module_profile: null,
              allowed_companies: ["PT Demo"],
              ai_policy: {
                ai_enabled: true,
                ai_mode: "draft_only",
                allowed_llm_providers: ["ollama"],
                max_transaction_amount_ai: "1000000",
                blocked_tools: [],
              },
            },
            tokens: {
              access_token: "token-expired",
              refresh_token: "refresh-1",
              expires_in_seconds: 900,
            },
          }),
          { status: 200 },
        ),
      )
      // 2. First GET /api/v0/docs/sales_invoice returns 401
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ error: "access token expired" }), { status: 401 }),
      )
      // 3. POST /api/v1/auth/refresh returns fresh tokens
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            principal: {
              auth_account_id: "acc-1",
              user_id: "budi",
              username: "budi",
              tier: "tier3_staff",
              device_id: "dev-1",
              session_id: "sess-1",
              roles: ["Sales User"],
              module_profile: null,
              allowed_companies: ["PT Demo"],
              ai_policy: {
                ai_enabled: true,
                ai_mode: "draft_only",
                allowed_llm_providers: ["ollama"],
                max_transaction_amount_ai: "1000000",
                blocked_tools: [],
              },
            },
            tokens: {
              access_token: "token-fresh",
              refresh_token: "refresh-2",
              expires_in_seconds: 900,
            },
          }),
          { status: 200 },
        ),
      )
      // 4. Retried GET /api/v0/docs/sales_invoice succeeds with Bearer token-fresh
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ items: [{ name: "SINV-001" }], total: 1 }), { status: 200 }),
      );

    vi.stubGlobal("fetch", fetchMock);

    render(
      <ThemeProvider>
        <AuthProvider>
          <LoginView />
        </AuthProvider>
      </ThemeProvider>,
    );

    fireEvent.change(screen.getByLabelText(/Nama Pengguna/i), {
      target: { value: "budi" },
    });
    fireEvent.change(screen.getByLabelText(/Kata Sandi/i), {
      target: { value: "Rahasia#2026" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Masuk$/i }));

    await waitFor(() => expect(fetchMock).toHaveBeenCalledTimes(2));

    let docs!: Awaited<ReturnType<typeof apiClient.listDocs>>;
    await act(async () => {
      docs = await apiClient.listDocs("sales_invoice");
    });
    expect(docs.total).toBe(1);
    expect(fetchMock).toHaveBeenCalledTimes(5);

    const lastCallHeaders = fetchMock.mock.calls[4][1]?.headers as Record<string, string>;
    expect(lastCallHeaders.Authorization).toBe("Bearer token-fresh");
  });

  it("rejects DeviceKeyBridge calls outside Tauri desktop when test fallback is disabled", async () => {
    const prodBridge = createDeviceKeyBridge({ allowTestFallback: false });
    await expect(prodBridge.getOrCreateDeviceKey()).rejects.toThrow(/__TAURI_INTERNALS__|Tauri/i);
    await expect(prodBridge.signChallenge("test-challenge")).rejects.toThrow(/__TAURI_INTERNALS__|Tauri/i);
  });

  it("renders SetupRoleWizard with Server and Client choices", () => {
    const onSelect = vi.fn();
    render(
      <ThemeProvider>
        <SetupRoleWizard onSelectRole={onSelect} />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByTestId("choose-role-server"));
    expect(onSelect).toHaveBeenCalledWith("server");

    fireEvent.click(screen.getByTestId("choose-role-client"));
    expect(onSelect).toHaveBeenCalledWith("client");
  });

  it("renders Tier 0 BootstrapWizard with 6-digit PIN and displays 8 recovery codes once after bootstrap", async () => {
    const fetchMock = vi.fn().mockResolvedValueOnce(
      new Response(
        JSON.stringify({
          principal: {
            auth_account_id: "acc-t0",
            user_id: "admin_server",
            username: "admin_server",
            tier: "tier0_admin_server",
            device_id: "desktop-browser-fallback",
            session_id: "sess-t0",
            roles: ["Administrator"],
            module_profile: null,
            allowed_companies: [],
            ai_policy: {
              ai_enabled: true,
              ai_mode: "full_with_confirmation",
              allowed_llm_providers: ["ollama"],
              max_transaction_amount_ai: "999999999",
              blocked_tools: [],
            },
          },
          tokens: {
            access_token: "t0-jwt",
            refresh_token: "t0-ref",
            expires_in_seconds: 900,
          },
          recovery_codes: [
            "AAAA-1111",
            "BBBB-2222",
            "CCCC-3333",
            "DDDD-4444",
            "EEEE-5555",
            "FFFF-6666",
            "GGGG-7777",
            "HHHH-8888",
          ],
          device_id: "desktop-browser-fallback",
        }),
        { status: 201 },
      ),
    );

    vi.stubGlobal("fetch", fetchMock);

    render(
      <ThemeProvider>
        <AuthProvider>
          <BootstrapWizard />
        </AuthProvider>
      </ThemeProvider>,
    );

    fireEvent.change(screen.getByLabelText(/Kode Lisensi \/ Aktivasi Server/i), {
      target: { value: "setup-tok-123" },
    });
    fireEvent.change(screen.getByLabelText(/Kata Sandi Kuat/i), {
      target: { value: "AdminServer!2026" },
    });
    fireEvent.change(screen.getByLabelText(/PIN Keamanan 6-Digit/i), {
      target: { value: "482910" },
    });
    fireEvent.click(
      screen.getByRole("button", { name: /Aktifkan & Kunci Komputer Server/i }),
    );

    await waitFor(() => expect(screen.getByTestId("recovery-codes-grid")).toBeInTheDocument());
    expect(screen.getByText("AAAA-1111")).toBeInTheDocument();
    expect(screen.getByText("HHHH-8888")).toBeInTheDocument();
    const sentBody = JSON.parse(String(fetchMock.mock.calls[0][1]?.body ?? "{}"));
    expect(sentBody.security_pin).toBe("482910");
  });

  it("renders optional Google Authenticator QR code in AdminServerConsole Keamanan & 2FA tab", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
      const url = String(input);
      if (url.endsWith("/api/v1/admin/accounts")) {
        return new Response(
          JSON.stringify([
            {
              auth_account_id: "acc-t0",
              user_id: "admin_server",
              username: "admin_server",
              tier: "tier0_admin_server",
              totp_enabled: false,
              security_pin_enabled: true,
              is_active: true,
              roles: ["Administrator"],
              module_profile: null,
              allowed_companies: [],
              ai_policy: {
                ai_enabled: true,
                ai_mode: "full_with_confirmation",
                allowed_llm_providers: ["ollama"],
                max_transaction_amount_ai: "999999999",
                blocked_tools: [],
              },
              last_login_at: null,
              created_at: "2026-12-24T00:00:00Z",
            },
          ]),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/auth/totp/enroll")) {
        return new Response(
          JSON.stringify({
            secret_base32: "JBSWY3DPEHPK3PXP",
            otpauth_url: "otpauth://totp/Countimo:admin_server?secret=JBSWY3DPEHPK3PXP",
          }),
          { status: 200 },
        );
      }
      return new Response(JSON.stringify({}), { status: 200 });
    });
    vi.stubGlobal("fetch", fetchMock);

    render(
      <ThemeProvider>
        <AdminServerConsole />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("tab", { name: /Keamanan & 2FA/i }));
    await waitFor(() =>
      expect(screen.getByRole("button", { name: /Aktifkan 2FA dengan QR Code/i })).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByRole("button", { name: /Aktifkan 2FA dengan QR Code/i }));
    await waitFor(() => expect(screen.getByTestId("totp-qr-image")).toBeInTheDocument());
    expect(screen.getByText("JBSWY3DPEHPK3PXP")).toBeInTheDocument();
  });

  it("renders AdminServerConsole tabs: accounts revoke, global kill-switch, backup SHA-256, and network wizard", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/api/v1/admin/accounts") && (!init?.method || init.method === "GET")) {
        return new Response(
          JSON.stringify([
            {
              auth_account_id: "acc-budi",
              user_id: "budi",
              username: "budi",
              tier: "tier3_staff",
              totp_enabled: false,
              is_active: true,
              roles: ["Sales User"],
              module_profile: null,
              allowed_companies: ["PT Demo"],
              ai_policy: {
                ai_enabled: true,
                ai_mode: "draft_only",
                allowed_llm_providers: ["ollama"],
                max_transaction_amount_ai: "25000000",
                blocked_tools: [],
              },
              last_login_at: null,
              created_at: "2026-12-02T12:00:00Z",
            },
          ]),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/admin/accounts/acc-budi/revoke")) {
        return new Response(JSON.stringify({ revoked: true, auth_account_id: "acc-budi" }), {
          status: 200,
        });
      }
      if (url.endsWith("/api/v1/setup/seed-indonesia-company") && init?.method === "POST") {
        return new Response(
          JSON.stringify({ company: "PT Demo", accounts: 120, print_formats: 5 }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/admin/kill-switch") && (!init?.method || init.method === "GET")) {
        return new Response(
          JSON.stringify({ global_disabled: false, disabled_accounts: [], reason: null }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/admin/kill-switch") && init?.method === "PUT") {
        return new Response(
          JSON.stringify({
            global_disabled: true,
            disabled_accounts: [],
            reason: "Darurat",
          }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/admin/backup")) {
        return new Response(
          JSON.stringify({
            backup_id: "bk-1",
            file_path: "/tmp/countimo.dump",
            sha256_hex: "a".repeat(64),
            size_bytes: 4096,
            backend_kind: "container_pg_cli",
            created_at: "2026-12-02T12:00:00Z",
          }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/admin/network/status")) {
        return new Response(
          JSON.stringify({
            tunnels: {
              cloudflared_available: true,
              cloudflared_version: "2026.1.0",
              tailscale_available: false,
              tailscale_version: null,
            },
            active_profile: null,
          }),
          { status: 200 },
        );
      }
      return new Response(JSON.stringify([]), { status: 200 });
    });

    vi.stubGlobal("fetch", fetchMock);

    render(
      <ThemeProvider>
        <AdminServerConsole />
      </ThemeProvider>,
    );

    await waitFor(() => expect(screen.getByText(/budi/)).toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: /Putuskan Sesi/i }));
    await waitFor(() =>
      expect(screen.getByText(/diputuskan secara instan/i)).toBeInTheDocument(),
    );

    fireEvent.change(screen.getByLabelText(/Perusahaan Diizinkan/i), {
      target: { value: "PT Demo" },
    });
    fireEvent.click(
      screen.getByRole("button", { name: /Siapkan Data Contoh/i }),
    );
    await waitFor(() =>
      expect(screen.getByText(/Data contoh perusahaan 'PT Demo' disiapkan/i)).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("tab", { name: /Kebijakan AI & Kill-Switch/i }));
    await waitFor(() => expect(screen.getByTestId("kill-switch-status")).toHaveTextContent("NORMAL"));
    fireEvent.click(screen.getByRole("button", { name: /Hentikan Semua AI Sekarang/i }));
    await waitFor(() =>
      expect(screen.getByTestId("kill-switch-status")).toHaveTextContent("TERKUNCI"),
    );

    fireEvent.click(screen.getByRole("tab", { name: /Backup & Restore/i }));
    fireEvent.click(screen.getByRole("button", { name: /Buat Backup Database Sekarang/i }));
    await waitFor(() => expect(screen.getByText(new RegExp("a".repeat(64)))).toBeInTheDocument());

    fireEvent.click(screen.getByRole("tab", { name: /Jaringan & Tunnel/i }));
    await waitFor(() => expect(screen.getByText(/Terdeteksi/)).toBeInTheDocument());
  });

  it("allows configuring a remote LAN/Tunnel server URL in LoginView and rejects unsafe URLs", async () => {
    expect(() => normalizeServerBaseUrl("ftp://192.168.1.10:8443")).toThrow(/http/i);
    expect(() => normalizeServerBaseUrl("http://user:pass@192.168.1.10:8443")).toThrow(
      /kata sandi/i,
    );

    const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
      if (String(input).endsWith("/api/v1/auth/challenge")) {
        return new Response(
          JSON.stringify({ challenge: "nomia-login:test-nonce", purpose: "login", expires_in_seconds: 60 }),
          { status: 200 },
        );
      }
      return new Response(
        JSON.stringify({
          principal: {
            auth_account_id: "acc-lan",
            user_id: "kasir@toko.id",
            username: "kasir",
            tier: "tier3_staff",
            device_id: "dev-lan",
            session_id: "sess-lan",
            roles: ["Sales User"],
            module_profile: null,
            allowed_companies: ["PT UAT Sejahtera"],
            ai_policy: {
              ai_enabled: true,
              ai_mode: "draft_only",
              allowed_llm_providers: ["ollama"],
              max_transaction_amount_ai: "1000000",
              blocked_tools: [],
            },
          },
          tokens: {
            access_token: "tok-lan",
            refresh_token: "ref-lan",
            expires_in_seconds: 900,
          },
        }),
        { status: 200, headers: { "x-called-url": String(input) } },
      );
    });
    vi.stubGlobal("fetch", fetchMock);

    render(
      <ThemeProvider>
        <AuthProvider>
          <LoginView />
        </AuthProvider>
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: /Pengaturan Alamat Server/i }));
    fireEvent.change(screen.getByLabelText(/Alamat Server Nomia/i), {
      target: { value: "http://192.168.10.50:8443/" },
    });
    fireEvent.change(screen.getByLabelText(/Nama Pengguna/i), {
      target: { value: "kasir" },
    });
    fireEvent.change(screen.getByLabelText(/Kata Sandi/i), {
      target: { value: "Kasir#2026" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Masuk$/i }));

    await waitFor(() => expect(fetchMock).toHaveBeenCalledTimes(2));
    expect(String(fetchMock.mock.calls[0][0])).toBe(
      "http://192.168.10.50:8443/api/v1/auth/challenge",
    );
    expect(String(fetchMock.mock.calls[1][0])).toBe(
      "http://192.168.10.50:8443/api/v1/auth/login",
    );
  });
});
