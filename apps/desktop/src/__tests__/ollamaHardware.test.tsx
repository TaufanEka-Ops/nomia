import { describe, expect, it } from "vitest";
import { rankOllamaModels } from "../ai/ollamaHardware";

describe("Ollama hardware ranking", () => {
  it("returns at most 5 models ranked with Terbaik first and Kurang Baik for heavy models on 8 GB PC", () => {
    const recs = rankOllamaModels(8, 4.5, null, ["qwen2.5:3b"]);
    expect(recs.length).toBeLessThanOrEqual(5);
    expect(recs.length).toBeGreaterThanOrEqual(3);
    expect(recs[0].tier).toBe("terbaik");
    expect(recs[0].label).toBe("Terbaik");
    expect(recs.some((r) => r.tier === "kurang_baik" && r.label === "Kurang Baik")).toBe(true);
    expect(recs.some((r) => r.model === "qwen2.5:3b" && r.installed)).toBe(true);
  });

  it("recommends stronger 14b model as Terbaik on 32 GB RAM / 12 GB VRAM machine", () => {
    const recs = rankOllamaModels(32, 24, 12, []);
    expect(recs.length).toBeLessThanOrEqual(5);
    expect(recs[0].tier).toBe("terbaik");
    expect(recs[0].intelligence_score).toBeGreaterThanOrEqual(84);
  });
});
