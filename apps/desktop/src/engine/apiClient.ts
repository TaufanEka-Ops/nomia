export interface DocListResponse {
  items: Record<string, unknown>[];
  total: number;
}

const DEFAULT_BASE_URL = "http://127.0.0.1:8443";

async function resolveBaseUrl(): Promise<string> {
  try {
    const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
    if (win.__TAURI_INTERNALS__) {
      const { invoke } = await import("@tauri-apps/api/core");
      const cfg = await invoke<{ api_base_url: string }>("ping_backend_config");
      if (cfg?.api_base_url) return cfg.api_base_url;
    }
  } catch {
    // Fallback to localhost dev endpoint when running in browser/Vitest
  }
  return DEFAULT_BASE_URL;
}

async function requestJson<T>(path: string, init?: RequestInit): Promise<T> {
  const baseUrl = await resolveBaseUrl();
  const resp = await fetch(`${baseUrl}${path}`, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers ?? {}),
    },
  });
  const text = await resp.text();
  const parsed = text ? (JSON.parse(text) as Record<string, unknown>) : {};
  if (!resp.ok) {
    const msg =
      typeof parsed.error === "string"
        ? parsed.error
        : `Permintaan gagal (${resp.status})`;
    throw new Error(msg);
  }
  return parsed as T;
}

export const apiClient = {
  checkHealth(): Promise<{ status: string; doctypes: number; physical_tables: number }> {
    return requestJson("/api/v0/health");
  },

  listDocs(slug: string, q = ""): Promise<DocListResponse> {
    const qs = q.trim() ? `?q=${encodeURIComponent(q.trim())}` : "";
    return requestJson(`/api/v0/docs/${encodeURIComponent(slug)}${qs}`);
  },

  getDoc(slug: string, name: string): Promise<Record<string, unknown>> {
    return requestJson(
      `/api/v0/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}`,
    );
  },

  createDoc(
    slug: string,
    payload: Record<string, unknown>,
  ): Promise<Record<string, unknown>> {
    return requestJson(`/api/v0/docs/${encodeURIComponent(slug)}`, {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  updateDoc(
    slug: string,
    name: string,
    payload: Record<string, unknown>,
  ): Promise<Record<string, unknown>> {
    return requestJson(
      `/api/v0/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}`,
      {
        method: "PUT",
        body: JSON.stringify(payload),
      },
    );
  },
};
