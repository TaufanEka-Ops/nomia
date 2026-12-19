import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { cellText, errorMessage, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  Field,
  GhostButton,
  PageHeader,
  PrimaryButton,
  inputStyle,
} from "./Phase3Shared";

function truncate(value: unknown, max = 240): string {
  const text = typeof value === "string" ? value : JSON.stringify(value ?? "");
  return text.length > max ? `${text.slice(0, max)}…` : text;
}

export function Phase3KnowledgeView() {
  const [bases, setBases] = useState<Record<string, unknown>[]>([]);
  const [sources, setSources] = useState<Record<string, unknown>[]>([]);
  const [selectedKb, setSelectedKb] = useState("");
  const [title, setTitle] = useState("");
  const [kbName, setKbName] = useState("");
  const [content, setContent] = useState("");
  const [query, setQuery] = useState("");
  const [searchKb, setSearchKb] = useState("");
  const [matches, setMatches] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const loadBases = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await apiClient.phase3.listKnowledgeBases();
      setBases(res.items);
      if (!selectedKb && res.items.length > 0) {
        setSelectedKb(String(res.items[0].name ?? ""));
      }
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat basis pengetahuan"));
    } finally {
      setLoading(false);
    }
  }, [selectedKb]);

  useEffect(() => {
    void loadBases();
  }, [loadBases]);

  const loadSources = async (name: string) => {
    if (!name) return;
    setSelectedKb(name);
    try {
      const res = await apiClient.phase3.listKnowledgeSources(name);
      setSources(res.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat sumber pengetahuan"));
    }
  };

  const ingest = async () => {
    if (!content.trim()) {
      setError("Isi pengetahuan wajib diisi sebelum ingest.");
      return;
    }
    setBusy("ingest");
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.ingestKnowledge({
        knowledge_base: kbName.trim() || undefined,
        title: title.trim() || undefined,
        content: content.trim(),
        source_type: "Text",
      });
      setNotice(
        `Ingest selesai: ${String(result.chunk_count ?? 0)} potongan disimpan pada ${String(result.knowledge_base ?? "-")}.`,
      );
      setContent("");
      await loadBases();
      if (result.knowledge_base) await loadSources(String(result.knowledge_base));
    } catch (err) {
      setError(errorMessage(err, "Gagal menjalankan ingest pengetahuan"));
    } finally {
      setBusy(null);
    }
  };

  const search = async () => {
    if (!query.trim()) {
      setError("Kata kunci pencarian wajib diisi.");
      return;
    }
    setBusy("search");
    setError(null);
    setNotice(null);
    try {
      const result = await apiClient.phase3.searchKnowledge(
        query.trim(),
        searchKb.trim(),
        10,
      );
      const found = Array.isArray(result.matches)
        ? (result.matches as Record<string, unknown>[])
        : [];
      setMatches(found);
      setNotice(`${found.length} potongan pengetahuan ditemukan.`);
    } catch (err) {
      setError(errorMessage(err, "Gagal mencari pengetahuan"));
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="knowledge">
      <PageHeader
        title="Flow Knowledge Base"
        subtitle="Ingest SOP/dokumen ke basis pengetahuan dan cari jawaban dengan retrieval leksikal."
        onReload={() => void loadBases()}
        loading={loading}
      />
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}
      <section className="countimo-card p-4 space-y-2">
        <div className="font-semibold text-[13px]">
          Basis Pengetahuan ({formatNumber(bases.length)})
        </div>
        <DataTable
          rows={bases}
          emptyText={loading ? "Memuat basis pengetahuan..." : "Belum ada basis pengetahuan."}
          columns={[
            { key: "name", label: "Nama" },
            { key: "title", label: "Judul" },
            { key: "sources", label: "Sumber" },
            { key: "chunks", label: "Potongan" },
          ]}
          actions={(row) => {
            const name = String(row.name ?? "");
            return (
              <GhostButton onClick={() => void loadSources(name)}>
                Lihat Sumber
              </GhostButton>
            );
          }}
        />
      </section>

      {selectedKb && sources.length > 0 && (
        <section className="countimo-card p-4 space-y-2">
          <div className="font-semibold text-[13px]">Sumber pada {selectedKb}</div>
          <DataTable
            rows={sources}
            emptyText="Belum ada sumber."
            columns={[
              { key: "name", label: "Kode" },
              { key: "title", label: "Judul" },
              { key: "source_type", label: "Tipe" },
              { key: "status", label: "Status" },
              { key: "chunk_count", label: "Potongan" },
            ]}
          />
        </section>
      )}

      <section className="countimo-card p-4 space-y-3">
        <div className="font-semibold text-[13px]">Tambah Pengetahuan (Teks)</div>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <Field label="Judul Sumber">
            <input value={title} onChange={(e) => setTitle(e.target.value)} style={inputStyle} />
          </Field>
          <Field label="Nama Basis Pengetahuan (opsional)">
            <input value={kbName} onChange={(e) => setKbName(e.target.value)} style={inputStyle} />
          </Field>
        </div>
        <Field label="Isi Pengetahuan / SOP">
          <textarea
            rows={4}
            value={content}
            onChange={(e) => setContent(e.target.value)}
            style={{ ...inputStyle, width: "100%" }}
          />
        </Field>
        <PrimaryButton onClick={() => void ingest()} disabled={busy !== null}>
          Ingest Pengetahuan
        </PrimaryButton>
      </section>

      <section className="countimo-card p-4 space-y-3">
        <div className="font-semibold text-[13px]">Cari Pengetahuan</div>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <Field label="Kata Kunci">
            <input value={query} onChange={(e) => setQuery(e.target.value)} style={inputStyle} />
          </Field>
          <Field label="Basis Pengetahuan (opsional)">
            <input
              value={searchKb}
              onChange={(e) => setSearchKb(e.target.value)}
              style={inputStyle}
            />
          </Field>
          <div className="flex items-end">
            <PrimaryButton onClick={() => void search()} disabled={busy !== null}>
              Cari
            </PrimaryButton>
          </div>
        </div>
        <DataTable
          rows={matches}
          emptyText="Belum ada hasil pencarian."
          columns={[
            { key: "knowledge_base", label: "Basis" },
            { key: "reference_doctype", label: "DocType" },
            { key: "reference_name", label: "Dokumen" },
            {
              key: "content",
              label: "Isi",
              render: (row) => truncate(row.content ?? cellText(row)),
            },
          ]}
        />
      </section>
    </div>
  );
}
