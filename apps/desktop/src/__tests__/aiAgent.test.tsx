import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { AiConfirmationDialog } from "../ai/AiConfirmationDialog";
import { LlmSettingsModal, type MaskedLlmProviderConfig } from "../ai/LlmSettingsModal";
import { REDACTED_PASSWORD, SemanticActionRegistry } from "../ai/SemanticActionRegistry";
import { AiPanelOverlay } from "../components/AiPanelOverlay";
import type { PreparedChallenge } from "../engine/contracts";
import { MetadataListView } from "../engine/MetadataListView";
import type { UiDoctypeSchema } from "../engine/types";
import { ThemeProvider } from "../theme/ThemeProvider";
import salesInvoiceFixture from "./fixtures/sales_invoice.json";

function sampleChallenge(overrides?: Partial<PreparedChallenge["preview"]>): PreparedChallenge {
  return {
    challenge_id: "chg-ui-1",
    session_id: "sess-1",
    auth_account_id: "acct-1",
    tool_name: "buat_dokumen_draf",
    canonical_payload_hash_hex: "ab".repeat(32),
    issued_at: "2026-12-02T10:00:00Z",
    expires_at: "2026-12-02T10:02:00Z",
    server_key_id: "srv-ed25519",
    server_signature_b64: "c2ln",
    preview: {
      tool_name: "buat_dokumen_draf",
      doctype: "sales_invoice",
      doc_name: "SI-0001",
      summary_id: "Buat draf Faktur Penjualan untuk Toko Berkah",
      changed_fields: [
        { fieldname: "customer", label_id: "Pelanggan", before: null, after: "Toko Berkah" },
      ],
      monetary_total: "1500000",
      gl_or_stock_impact: "Menyimpan draf (docstatus = 0), belum memposting GL/Stok",
      untrusted_taint: false,
      taint_sources: [],
      requires_pin_or_totp: false,
      ...overrides,
    },
  };
}

describe("Sub-Milestone 1C — Zero-Trust AI UI & SemanticActionRegistry (S1C-3)", () => {
  it("TC-AI-03: SemanticActionRegistry redacts Password fields, fills form & child grid, highlights review, and isolates AiConfirmationDialog", async () => {
    const container = document.createElement("div");
    container.innerHTML = `
      <div data-countimo-route="/penjualan/sales_invoice" data-countimo-doctype="sales_invoice">
        <input data-countimo-field="customer" value="Pelanggan Awal" />
        <input data-countimo-field="api_secret" type="password" value="rahasia-xyz" />
        <input data-countimo-field="password" type="text" value="rahasia-abc" />
        <div data-countimo-table="items">
          <button type="button" data-countimo-action="add_row_items">Tambah Baris</button>
          <input data-countimo-field="items.0.item_code" value="" />
          <input data-countimo-field="items.0.qty" value="" />
        </div>
        <button type="button" data-countimo-action="save_sales_invoice">Simpan Draf</button>
      </div>
      <div data-countimo-isolated="confirmation-dialog">
        <input data-countimo-field="pin_rahasia_dialog" value="123456" />
      </div>
    `;
    document.body.appendChild(container);

    const directSaveSpy = vi.fn();
    container
      .querySelector('[data-countimo-action="save_sales_invoice"]')!
      .addEventListener("click", directSaveSpy);

    const prepareSpy = vi.fn(async () => sampleChallenge());
    const registry = new SemanticActionRegistry({
      root: container,
      onPrepareCommit: prepareSpy,
    });

    // 1. ui.baca_layar_aktif redacts Password fields and ignores isolated confirmation dialog
    const screenSnap = await registry.execute({ action: "ui.baca_layar_aktif" });
    const values = screenSnap.values as Record<string, unknown>;
    expect(values.customer).toBe("Pelanggan Awal");
    expect(values.api_secret).toBe(REDACTED_PASSWORD);
    expect(values.password).toBe(REDACTED_PASSWORD);
    expect(values.pin_rahasia_dialog).toBeUndefined();

    // 2. ui.isi_field_formulir & ui.isi_baris_tabel_anak & ui.sorot_field_butuh_review
    await registry.execute({
      action: "ui.isi_field_formulir",
      params: { peta_field: { customer: "Toko Berkah" } },
    });
    expect(
      (container.querySelector('[data-countimo-field="customer"]') as HTMLInputElement).value,
    ).toBe("Toko Berkah");

    await registry.execute({
      action: "ui.isi_baris_tabel_anak",
      params: {
        tabel: "items",
        baris: [{ item_code: "KOPI-01", qty: "5" }],
      },
    });
    expect(
      (container.querySelector('[data-countimo-field="items.0.item_code"]') as HTMLInputElement)
        .value,
    ).toBe("KOPI-01");

    await registry.execute({
      action: "ui.sorot_field_butuh_review",
      params: {
        fields: [{ fieldname: "customer", note: "Cocokkan NPWP pelanggan" }],
      },
    });
    const custEl = container.querySelector('[data-countimo-field="customer"]') as HTMLElement;
    expect(custEl.getAttribute("data-countimo-review")).toBe("true");
    expect(custEl.getAttribute("data-countimo-review-note")).toBe("Cocokkan NPWP pelanggan");

    // 3. Cannot target AiConfirmationDialog
    await expect(
      registry.execute({
        action: "ui.navigasi_menu",
        params: { rute: "/ai_confirmation_dialog" },
      }),
    ).rejects.toThrow(/terisolasi/i);

    // 4. ui.simpan_draf forces /prepare instead of clicking save button
    await registry.execute({
      action: "ui.simpan_atau_submit",
      params: { kind: "ui.simpan_draf", doctype: "sales_invoice" },
    });
    expect(prepareSpy).toHaveBeenCalledTimes(1);
    expect(directSaveSpy).not.toHaveBeenCalled();

    document.body.removeChild(container);
  });

  it("AiConfirmationDialog enforces event.isTrusted, renders taint warning banner, Decimal total, and PIN gate", async () => {
    const onConfirm = vi.fn();
    const challenge = sampleChallenge({
      untrusted_taint: true,
      taint_sources: ["lampiran:faktur_pemasok.pdf"],
      requires_pin_or_totp: true,
    });

    render(
      <AiConfirmationDialog
        challenge={challenge}
        onConfirm={onConfirm}
        onCancel={vi.fn()}
      />,
    );

    expect(screen.getByTestId("untrusted-taint-banner")).toHaveTextContent(
      /lampiran:faktur_pemasok\.pdf/i,
    );
    expect(screen.getByText(/1\.500\.000/)).toBeInTheDocument();

    const confirmBtn = screen.getByTestId("confirm-execute-btn") as HTMLButtonElement;
    expect(confirmBtn.disabled).toBe(true);

    // Enter PIN/TOTP
    fireEvent.change(screen.getByTestId("confirm-pin-totp-input"), {
      target: { value: "654321" },
    });
    expect(confirmBtn.disabled).toBe(false);

    // Synthetic / untrusted click (isTrusted === false) MUST be rejected
    fireEvent.click(confirmBtn);
    expect(onConfirm).not.toHaveBeenCalled();
    expect(screen.getByTestId("untrusted-click-error")).toBeInTheDocument();

    // Real trusted human click (event.isTrusted === true) succeeds
    const reactPropsKey = Object.keys(confirmBtn).find((k) => k.startsWith("__reactProps$"));
    expect(reactPropsKey).toBeDefined();
    const reactProps = (confirmBtn as unknown as Record<string, { onClick: (e: unknown) => void }>)[
      reactPropsKey!
    ];
    await act(async () => {
      reactProps.onClick({
        isTrusted: true,
        preventDefault: vi.fn(),
        stopPropagation: vi.fn(),
      });
    });
    await waitFor(() => {
      expect(onConfirm).toHaveBeenCalledWith("654321");
    });
  });

  it("LlmSettingsModal manages 4 LLM providers via Tauri commands with zero localStorage secret exposure", async () => {
    const setItemSpy = vi.spyOn(Storage.prototype, "setItem");

    const invokeMock = vi.fn(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "load_llm_provider_config") {
        const pid = String(args?.providerId ?? "open_ai_compat");
        const cfg: MaskedLlmProviderConfig = {
          provider_id: pid,
          kind: pid as MaskedLlmProviderConfig["kind"],
          base_url: pid === "ollama" ? "http://127.0.0.1:11434" : "https://api.example.com",
          model: "test-model",
          has_api_key: false,
          masked_key_hint: null,
          is_active: true,
        };
        return cfg;
      }
      if (cmd === "save_llm_provider_config") {
        const inp = args?.input as { provider_id: string; kind: MaskedLlmProviderConfig["kind"]; base_url: string; model: string };
        return {
          provider_id: inp.provider_id,
          kind: inp.kind,
          base_url: inp.base_url,
          model: inp.model,
          has_api_key: true,
          masked_key_hint: "••••9999",
          is_active: true,
        };
      }
      return {};
    });

    render(
      <LlmSettingsModal
        open={true}
        onClose={vi.fn()}
        invokeFn={invokeMock as <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>}
      />,
    );

    // Verify all 4 provider tabs exist
    expect(screen.getByTestId("llm-provider-tab-open_ai_compat")).toBeInTheDocument();
    expect(screen.getByTestId("llm-provider-tab-gemini")).toBeInTheDocument();
    expect(screen.getByTestId("llm-provider-tab-anthropic")).toBeInTheDocument();
    expect(screen.getByTestId("llm-provider-tab-ollama")).toBeInTheDocument();

    const keyInput = screen.getByTestId("llm-api-key-input") as HTMLInputElement;
    fireEvent.change(keyInput, { target: { value: "sk-super-secret-9999" } });
    fireEvent.click(screen.getByTestId("llm-save-btn"));

    await waitFor(() => {
      expect(screen.getByTestId("llm-settings-status")).toBeInTheDocument();
    });
    expect(keyInput.value).toBe("");
    expect(setItemSpy).not.toHaveBeenCalled();
    setItemSpy.mockRestore();
  });

  it("DeepSeek preset fills the official endpoint and saves through save_llm_provider_config", async () => {
    const setItemSpy = vi.spyOn(Storage.prototype, "setItem");
    const invokeMock = vi.fn(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "list_llm_provider_configs") return [];
      if (cmd === "load_llm_provider_config") {
        throw new Error("konfigurasi LLM belum tersimpan");
      }
      if (cmd === "save_llm_provider_config") {
        const inp = args?.input as {
          provider_id: string;
          kind: MaskedLlmProviderConfig["kind"];
          base_url: string;
          model: string;
        };
        return {
          provider_id: inp.provider_id,
          kind: inp.kind,
          base_url: inp.base_url,
          model: inp.model,
          has_api_key: true,
          masked_key_hint: "••••4321",
          is_active: true,
        } satisfies MaskedLlmProviderConfig;
      }
      return {};
    });

    render(
      <LlmSettingsModal
        open={true}
        onClose={vi.fn()}
        invokeFn={invokeMock as <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>}
      />,
    );

    fireEvent.click(screen.getByTestId("llm-preset-deepseek"));
    await waitFor(() => {
      expect((screen.getByTestId("llm-base-url-input") as HTMLInputElement).value).toBe(
        "https://api.deepseek.com/v1",
      );
    });
    expect((screen.getByTestId("llm-model-input") as HTMLInputElement).value).toBe("deepseek-chat");

    fireEvent.change(screen.getByTestId("llm-api-key-input"), {
      target: { value: "sk-deepseek-secret-4321" },
    });
    fireEvent.click(screen.getByTestId("llm-save-btn"));

    await waitFor(() => {
      expect(screen.getByTestId("llm-settings-status")).toBeInTheDocument();
    });

    const saveCall = invokeMock.mock.calls.find(([cmd]) => cmd === "save_llm_provider_config");
    expect(saveCall).toBeDefined();
    expect(saveCall?.[1]?.input).toMatchObject({
      provider_id: "deepseek",
      kind: "open_ai_compat",
      base_url: "https://api.deepseek.com/v1",
      model: "deepseek-chat",
      set_active: true,
    });
    expect((screen.getByTestId("llm-api-key-input") as HTMLInputElement).value).toBe("");
    expect(setItemSpy).not.toHaveBeenCalled();
    setItemSpy.mockRestore();
  });

  it("Ollama Lokal tab scans local models via scan_llm_models and lets the user pick one", async () => {
    const invokeMock = vi.fn(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "list_llm_provider_configs") return [];
      if (cmd === "load_llm_provider_config") {
        throw new Error("belum ada konfigurasi tersimpan");
      }
      if (cmd === "scan_llm_models") {
        expect(args?.input).toMatchObject({
          kind: "ollama",
          base_url: "http://127.0.0.1:11434",
        });
        return ["qwen2.5:7b", "llama3.1:8b"];
      }
      if (cmd === "save_llm_provider_config") {
        const inp = args?.input as {
          provider_id: string;
          kind: MaskedLlmProviderConfig["kind"];
          base_url: string;
          model: string;
        };
        return {
          provider_id: inp.provider_id,
          kind: inp.kind,
          base_url: inp.base_url,
          model: inp.model,
          has_api_key: false,
          masked_key_hint: null,
          is_active: true,
        } satisfies MaskedLlmProviderConfig;
      }
      return {};
    });

    render(
      <LlmSettingsModal
        open={true}
        onClose={vi.fn()}
        invokeFn={invokeMock as <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>}
      />,
    );

    fireEvent.click(screen.getByTestId("llm-provider-tab-ollama"));
    expect((screen.getByTestId("llm-base-url-input") as HTMLInputElement).value).toBe(
      "http://127.0.0.1:11434",
    );
    fireEvent.click(screen.getByTestId("llm-scan-btn"));

    const option = await screen.findByTestId("llm-model-option-llama3.1:8b");
    fireEvent.click(option);
    expect((screen.getByTestId("llm-model-input") as HTMLInputElement).value).toBe("llama3.1:8b");

    fireEvent.click(screen.getByTestId("llm-save-btn"));
    await waitFor(() => {
      expect(screen.getByTestId("llm-settings-status")).toBeInTheDocument();
    });
    const saveCall = invokeMock.mock.calls.find(([cmd]) => cmd === "save_llm_provider_config");
    expect(saveCall?.[1]?.input).toMatchObject({
      provider_id: "ollama",
      kind: "ollama",
      base_url: "http://127.0.0.1:11434",
      model: "llama3.1:8b",
    });
  });

  it("Custom Provider tab supports optional API key, model scan, and saving a custom provider", async () => {
    const invokeMock = vi.fn(async (cmd: string, args?: Record<string, unknown>) => {
      if (cmd === "list_llm_provider_configs") return [];
      if (cmd === "load_llm_provider_config") {
        throw new Error("belum ada konfigurasi tersimpan");
      }
      if (cmd === "scan_llm_models") {
        expect(args?.input).toMatchObject({
          kind: "open_ai_compat",
          base_url: "https://hunyuan.example.com/v1",
          api_key: "sk-custom-123456",
          provider_id: "tencent_hunyuan",
        });
        return ["hunyuan-lite", "hunyuan-turbo"];
      }
      if (cmd === "save_llm_provider_config") {
        const inp = args?.input as {
          provider_id: string;
          kind: MaskedLlmProviderConfig["kind"];
          base_url: string;
          model: string;
        };
        return {
          provider_id: inp.provider_id,
          kind: inp.kind,
          base_url: inp.base_url,
          model: inp.model,
          has_api_key: true,
          masked_key_hint: "••••3456",
          is_active: true,
        } satisfies MaskedLlmProviderConfig;
      }
      return {};
    });

    render(
      <LlmSettingsModal
        open={true}
        onClose={vi.fn()}
        invokeFn={invokeMock as <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>}
      />,
    );

    fireEvent.click(screen.getByTestId("llm-mode-tab-custom"));
    fireEvent.change(screen.getByTestId("llm-provider-id-input"), {
      target: { value: "tencent_hunyuan" },
    });
    fireEvent.change(screen.getByTestId("llm-base-url-input"), {
      target: { value: "https://hunyuan.example.com/v1" },
    });
    fireEvent.change(screen.getByTestId("llm-api-key-input"), {
      target: { value: "sk-custom-123456" },
    });

    fireEvent.click(screen.getByTestId("llm-scan-btn"));
    const option = await screen.findByTestId("llm-model-option-hunyuan-turbo");
    fireEvent.click(option);
    expect((screen.getByTestId("llm-model-input") as HTMLInputElement).value).toBe(
      "hunyuan-turbo",
    );

    fireEvent.click(screen.getByTestId("llm-save-btn"));
    await waitFor(() => {
      expect(screen.getByTestId("llm-settings-status")).toBeInTheDocument();
    });
    const saveCall = invokeMock.mock.calls.find(([cmd]) => cmd === "save_llm_provider_config");
    expect(saveCall?.[1]?.input).toMatchObject({
      provider_id: "tencent_hunyuan",
      kind: "open_ai_compat",
      base_url: "https://hunyuan.example.com/v1",
      model: "hunyuan-turbo",
      api_key: "sk-custom-123456",
      set_active: true,
    });
  });

  it("TC-UI-03 & AiPanelOverlay: displays citations, UI action feed, confirmation dialog, and hides Right Insight Card on <1360px", async () => {
    const siSchema = salesInvoiceFixture as unknown as UiDoctypeSchema;
    const onSendTurn = vi.fn(async () => ({
      reply: "Draf faktur disiapkan.",
      citations: ["doc:sales_invoice", "lampiran:nota.pdf"],
      ui_actions_executed: [{ action: "ui.isi_field_formulir" as const, params: { peta_field: { customer: "Toko A" } } }],
      pending_challenge: sampleChallenge({ untrusted_taint: true, taint_sources: ["lampiran:nota.pdf"] }),
      pending_tool_args: { doctype: "sales_invoice" },
    }));

    render(
      <ThemeProvider>
        <div className="flex">
          <MetadataListView
            schema={siSchema}
            rows={[]}
            total={0}
            loading={false}
            error={null}
            searchQuery=""
            aiOpen={true}
            isNarrowViewport={true}
            onSearchChange={vi.fn()}
            onRefresh={vi.fn()}
            onCreateNew={vi.fn()}
            onOpenRow={vi.fn()}
            onAskAi={vi.fn()}
          />
          <AiPanelOverlay
            open={true}
            activeLabel="Faktur Penjualan"
            isNarrowViewport={true}
            onClose={vi.fn()}
            onSendTurn={onSendTurn}
          />
        </div>
      </ThemeProvider>,
    );

    // Right Insight Card must be hidden when AI panel is open on <1360px
    expect(screen.queryByTestId("right-insight-card")).not.toBeInTheDocument();
    expect(screen.getByTestId("panel-ai")).toHaveAttribute("data-narrow", "true");

    const input = screen.getByPlaceholderText(/Tanya AI atau unggah nota/i);
    fireEvent.change(input, { target: { value: "Buat draf faktur dari nota" } });
    fireEvent.click(screen.getByRole("button", { name: /Kirim pesan AI/i }));

    await waitFor(() => {
      expect(screen.getAllByTestId("ai-citation-chip").length).toBeGreaterThanOrEqual(2);
    });
    expect(screen.getByTestId("ai-ui-action-feed")).toHaveTextContent("ui.isi_field_formulir");
    expect(screen.getByRole("dialog", { name: /Dialog Konfirmasi Kriptografis AI/i })).toBeInTheDocument();
  });
});
