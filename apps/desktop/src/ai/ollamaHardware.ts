export type ModelFitTier = "terbaik" | "menengah" | "cukup" | "kurang_baik";

export interface OllamaModelRecommendation {
  model: string;
  label: string;
  tier: ModelFitTier;
  est_ram_gb: number;
  intelligence_score: number;
  installed: boolean;
  reason: string;
  warning?: string | null;
}

export interface LocalHardwareScanResult {
  total_ram_gb: number;
  available_ram_gb: number;
  cpu_name: string;
  cpu_cores: number;
  gpu_name: string | null;
  vram_gb: number | null;
  ollama_installed: boolean;
  ollama_running: boolean;
  installed_models: string[];
  stability_warning: string;
  recommendations: OllamaModelRecommendation[];
}

export interface OllamaInstallResult {
  ok: boolean;
  installed: boolean;
  running: boolean;
  message: string;
  manual_command?: string | null;
}

interface CandidateModel {
  model: string;
  estRamGb: number;
  intelligence: number;
  note: string;
}

const MODEL_CATALOG: CandidateModel[] = [
  { model: "qwen2.5:14b", estRamGb: 10.5, intelligence: 94, note: "Sangat kuat untuk analisa akuntansi, pajak & bahasa Indonesia." },
  { model: "deepseek-r1:14b", estRamGb: 10.5, intelligence: 92, note: "Unggul untuk penalaran bertahap & audit jurnal." },
  { model: "qwen2.5:7b", estRamGb: 5.5, intelligence: 84, note: "Seimbang antara kecerdasan, bahasa Indonesia & kecepatan." },
  { model: "llama3.1:8b", estRamGb: 5.8, intelligence: 82, note: "Stabil untuk instruksi umum & ringkasan dokumen." },
  { model: "deepseek-r1:7b", estRamGb: 5.5, intelligence: 80, note: "Baik untuk logika hitungan dengan ukuran menengah." },
  { model: "phi3.5:3.8b", estRamGb: 3.0, intelligence: 70, note: "Hemat RAM dan responsif di laptop standar." },
  { model: "qwen2.5:3b", estRamGb: 2.5, intelligence: 68, note: "Cepat di CPU & cocok untuk RAM 8 GB." },
  { model: "llama3.2:3b", estRamGb: 2.5, intelligence: 65, note: "Ringan untuk tanya jawab & draf singkat." },
  { model: "qwen2.5:1.5b", estRamGb: 1.4, intelligence: 52, note: "Paling ringan untuk PC RAM terbatas (4–6 GB)." },
];

export const STABILITY_WARNING_TEXT =
  "Model AI lokal memakai RAM/VRAM besar. Kurangi aplikasi berat dan terlalu banyak tab browser saat AI lokal aktif untuk mencegah stuttering atau crash (Out-of-Memory).";

/**
 * Ranks up to 5 local Ollama models ordered by highest intelligence that fits smoothly
 * within the machine's effective memory budget (VRAM if dedicated GPU exists, otherwise RAM minus OS headroom).
 */
export function rankOllamaModels(
  totalRamGb: number,
  availableRamGb: number,
  vramGb: number | null,
  installedModels: string[],
): OllamaModelRecommendation[] {
  const installedSet = new Set(installedModels.map((m) => m.trim().toLowerCase()));
  // Effective safe memory budget (keep ~3.5 GB headroom for OS + Countimo + browser on RAM-only machines).
  const safeRamBudget = Math.max(1.5, totalRamGb - 3.5);
  const effectiveBudget =
    vramGb && vramGb >= 4.0 ? Math.max(vramGb * 0.9, safeRamBudget * 0.85) : safeRamBudget;

  const scored = MODEL_CATALOG.map((c) => {
    const fitsSmoothly = c.estRamGb <= effectiveBudget * 0.82;
    const fitsTight = c.estRamGb <= effectiveBudget;
    const ramTight = c.estRamGb > Math.max(1.0, availableRamGb - 1.5);
    const isInstalled =
      installedSet.has(c.model.toLowerCase()) ||
      installedSet.has(`${c.model.toLowerCase()}:latest`);
    return { ...c, fitsSmoothly, fitsTight, ramTight, isInstalled };
  });

  // Prefer models that fit smoothly/tightly sorted by intelligence descending, plus 1 cautionary heavy model if available.
  const fitting = scored
    .filter((s) => s.fitsTight)
    .sort((a, b) => b.intelligence - a.intelligence || a.estRamGb - b.estRamGb);
  const tooHeavy = scored
    .filter((s) => !s.fitsTight)
    .sort((a, b) => a.estRamGb - b.estRamGb);

  const picked: typeof scored = fitting.slice(0, 4);
  if (tooHeavy.length > 0 && picked.length < 5) {
    picked.push(tooHeavy[0]);
  }
  if (picked.length === 0) {
    picked.push(...scored.slice(-3));
  }

  return picked.slice(0, 5).map((item, idx) => {
    let tier: ModelFitTier;
    let label: string;
    if (!item.fitsTight) {
      tier = "kurang_baik";
      label = "Kurang Baik";
    } else if (idx === 0 && item.fitsSmoothly) {
      tier = "terbaik";
      label = "Terbaik";
    } else if (item.fitsSmoothly && idx <= 2 && item.intelligence >= 68) {
      tier = "menengah";
      label = "Menengah";
    } else if (item.fitsTight) {
      tier = "cukup";
      label = "Cukup";
    } else {
      tier = "kurang_baik";
      label = "Kurang Baik";
    }

    let warning: string | null = null;
    if (!item.fitsTight) {
      warning = `Membutuhkan ~${item.estRamGb} GB; berisiko stuttering/crash di perangkat ini.`;
    } else if (item.ramTight) {
      warning = `RAM tersedia saat ini (${availableRamGb.toFixed(1)} GB) cukup sempit. Tutup tab browser / aplikasi berat dulu.`;
    }

    return {
      model: item.model,
      label,
      tier,
      est_ram_gb: item.estRamGb,
      intelligence_score: item.intelligence,
      installed: item.isInstalled,
      reason: item.note,
      warning,
    };
  });
}

/** Browser dev fallback when Tauri native hardware scan command is unavailable. */
export async function scanHardwareBrowserFallback(
  baseUrl: string,
): Promise<LocalHardwareScanResult> {
  const nav = navigator as Navigator & { deviceMemory?: number };
  const totalRam = nav.deviceMemory && nav.deviceMemory > 0 ? nav.deviceMemory : 8;
  const approxAvail = Math.max(2, Number((totalRam * 0.6).toFixed(1)));
  const cores = navigator.hardwareConcurrency || 4;
  const cleanUrl = (baseUrl || "http://127.0.0.1:11434").trim().replace(/\/+$/, "");

  let ollamaRunning = false;
  let installedModels: string[] = [];
  try {
    const resp = await fetch(`${cleanUrl}/api/tags`);
    if (resp.ok) {
      ollamaRunning = true;
      const data = (await resp.json()) as { models?: Array<{ name?: string; model?: string }> };
      installedModels = (data.models ?? [])
        .map((m) => (m.name ?? m.model ?? "").trim())
        .filter(Boolean);
    }
  } catch {
    ollamaRunning = false;
  }

  return {
    total_ram_gb: totalRam,
    available_ram_gb: approxAvail,
    cpu_name: `CPU Browser Estimate (${cores} core)`,
    cpu_cores: cores,
    gpu_name: null,
    vram_gb: null,
    ollama_installed: ollamaRunning,
    ollama_running: ollamaRunning,
    installed_models: installedModels,
    stability_warning: STABILITY_WARNING_TEXT,
    recommendations: rankOllamaModels(totalRam, approxAvail, null, installedModels),
  };
}
