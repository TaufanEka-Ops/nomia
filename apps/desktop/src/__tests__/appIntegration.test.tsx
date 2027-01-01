import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import workspacesSpec from "../../../../specs/navigation/workspaces.json";
import { AREA_WORKSPACES, App } from "../App";
import { apiClient, clearApiSession, configureApiSession } from "../engine/apiClient";
import salesInvoiceFixture from "./fixtures/sales_invoice.json";

describe("Phase 1 Integrated Desktop Shell (Auth + Boot + Admin + AI)", () => {
  beforeEach(() => {
    clearApiSession();
    vi.restoreAllMocks();
  });

  it("apiClient.getMetaDoctype sends Bearer authorization and If-None-Match ETag", async () => {
    configureApiSession({ accessToken: "jwt-meta-1", refreshToken: null });
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(
        new Response(JSON.stringify(salesInvoiceFixture), {
          status: 200,
          headers: { ETag: '"etag-si-1"' },
        }),
      )
      .mockResolvedValueOnce(new Response(null, { status: 304 }));
    vi.stubGlobal("fetch", fetchMock);

    const first = await apiClient.getMetaDoctype("sales_invoice");
    expect(first.status).toBe(200);
    if (first.status === 200) {
      expect(first.etag).toBe('"etag-si-1"');
      expect(first.schema.slug).toBe("sales_invoice");
    }

    const second = await apiClient.getMetaDoctype("sales_invoice", '"etag-si-1"');
    expect(second.status).toBe(304);

    const hdrs1 = fetchMock.mock.calls[0][1]?.headers as Record<string, string>;
    expect(hdrs1.Authorization).toBe("Bearer jwt-meta-1");
    const hdrs2 = fetchMock.mock.calls[1][1]?.headers as Record<string, string>;
    expect(hdrs2["If-None-Match"]).toBe('"etag-si-1"');
  });

  it("App routes unauthenticated users to LoginView and unlocks Tier 0 Admin Server Console after login", async () => {
    const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
      const url = String(input);
      if (url.endsWith("/api/v1/auth/bootstrap/status")) {
        return new Response(
          JSON.stringify({
            locked: true,
            tier0_exists: true,
            setup_token_issued: false,
            is_loopback: true,
            has_proxy_headers: false,
          }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/auth/challenge")) {
        return new Response(
          JSON.stringify({ challenge: "nomia-login:test-nonce", purpose: "login", expires_in_seconds: 60 }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/auth/login")) {
        return new Response(
          JSON.stringify({
            principal: {
              auth_account_id: "t0-acc",
              user_id: "Administrator",
              username: "admin_server",
              tier: "tier0_admin_server",
              device_id: "srv-dev",
              session_id: "sess-t0",
              roles: ["Administrator", "System Manager"],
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
              access_token: "jwt-t0",
              refresh_token: "ref-t0",
              expires_in_seconds: 900,
            },
          }),
          { status: 200 },
        );
      }
      if (url.endsWith("/api/v1/boot")) {
        return new Response(
          JSON.stringify({
            principal: {
              auth_account_id: "t0-acc",
              user_id: "Administrator",
              username: "admin_server",
              tier: "tier0_admin_server",
              device_id: "srv-dev",
              session_id: "sess-t0",
              roles: ["Administrator", "System Manager"],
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
            manifest: [],
            glossary: [],
            sidebars: [],
            workspaces: [],
            allowed_modules: [],
            kill_switch: { global_disabled: false, disabled_accounts: [], reason: null },
          }),
          { status: 200 },
        );
      }
      if (url.includes("/api/v1/meta/doctypes/")) {
        return new Response(JSON.stringify(salesInvoiceFixture), { status: 200 });
      }
      if (url.includes("/api/v1/docs/")) {
        return new Response(JSON.stringify({ items: [], total: 0 }), { status: 200 });
      }
      if (url.endsWith("/api/v1/admin/accounts")) {
        return new Response(JSON.stringify([]), { status: 200 });
      }
      return new Response(JSON.stringify({}), { status: 200 });
    });

    vi.stubGlobal("fetch", fetchMock);

    render(<App />);

    await waitFor(() =>
      expect(screen.getByTestId("choose-role-server")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByTestId("choose-role-server"));

    await waitFor(() =>
      expect(screen.getByRole("heading", { name: /Masuk ke Nomia/i })).toBeInTheDocument(),
    );

    fireEvent.change(screen.getByLabelText(/Nama Pengguna/i), {
      target: { value: "admin_server" },
    });
    fireEvent.change(screen.getByLabelText(/Kata Sandi/i), {
      target: { value: "AdminServer!2026" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Masuk$/i }));

    await waitFor(() =>
      expect(screen.getByRole("button", { name: /Admin Server/i })).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByRole("button", { name: /Admin Server/i }));
    await waitFor(() =>
      expect(screen.getByRole("tab", { name: /Kebijakan AI & Kill-Switch/i })).toBeInTheDocument(),
    );
  });

  it("AREA_WORKSPACES maps all 26 active workspaces across all 11 navigation areas", () => {
    const mapped = Object.values(AREA_WORKSPACES).flat();
    const specNames = workspacesSpec.workspaces.map((w) => w.name);
    expect(specNames).toHaveLength(26);
    expect(mapped).toHaveLength(26);
    for (const name of specNames) {
      expect(mapped).toContain(name);
    }
  });
});
