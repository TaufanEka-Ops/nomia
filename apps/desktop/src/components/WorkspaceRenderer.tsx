import { useMemo } from "react";
import { ArrowRight, FileSpreadsheet, FolderKanban, Layers } from "lucide-react";
import type { WorkspaceLinkSpec, WorkspaceSpec } from "../engine/contracts";
import { TermHint } from "../engine/TermHint";
import type { UiManifestEntry } from "../engine/types";

interface WorkspaceRendererProps {
  workspace: WorkspaceSpec;
  manifest: UiManifestEntry[];
  onOpenDoctype: (slug: string) => void;
  onAskAi?: (topic: string) => void;
}

interface LinkGroupCard {
  title: string;
  links: WorkspaceLinkSpec[];
}

function toSlugFallback(name: string): string {
  return name
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
}

export function WorkspaceRenderer({
  workspace,
  manifest,
  onOpenDoctype,
  onAskAi,
}: WorkspaceRendererProps) {
  const byName = useMemo(() => {
    const map = new Map<string, UiManifestEntry>();
    for (const entry of manifest) {
      map.set(entry.name, entry);
      map.set(entry.slug, entry);
    }
    return map;
  }, [manifest]);

  const cards = useMemo<LinkGroupCard[]>(() => {
    const out: LinkGroupCard[] = [];
    let current: LinkGroupCard | null = null;
    for (const lnk of workspace.links) {
      if (lnk.hidden) continue;
      if (lnk.link_type === "Card Break") {
        current = { title: lnk.label_id, links: [] };
        out.push(current);
      } else {
        if (!current) {
          current = { title: "Tautan Utama", links: [] };
          out.push(current);
        }
        current.links.push(lnk);
      }
    }
    return out.filter((c) => c.links.length > 0);
  }, [workspace.links]);

  const resolveSlug = (linkTo?: string | null): string | null => {
    if (!linkTo) return null;
    const hit = byName.get(linkTo) ?? byName.get(toSlugFallback(linkTo));
    return hit?.slug ?? null;
  };

  return (
    <div
      data-countimo-route={`/workspace/${toSlugFallback(workspace.name)}`}
      className="space-y-4 overflow-y-auto h-full pr-1"
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <h1
              className="m-0 font-semibold"
              style={{ fontSize: "var(--fs-h1)", color: "var(--text-primary)" }}
            >
              {workspace.label_id}
            </h1>
            <TermHint
              glossaryKey={toSlugFallback(workspace.module)}
              inlineText={`Ruang kerja terpadu modul ${workspace.label_id} (disaring otomatis oleh Module Profile & DocPerm).`}
              onAskAi={onAskAi}
            />
          </div>
          <p
            className="m-0 mt-0.5"
            style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}
          >
            Pintasan cepat dan menu terstruktur modul {workspace.label_id}
          </p>
        </div>
      </div>

      {workspace.shortcuts.length > 0 && (
        <section className="countimo-card p-4 space-y-3">
          <div className="flex items-center gap-2 font-semibold text-[13.5px]">
            <Layers size={16} className="text-brand-500 dark:text-brand-400" />
            <span>Pintasan Utama</span>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5">
            {workspace.shortcuts.map((sc) => {
              const targetSlug = resolveSlug(sc.link_to);
              const entry = targetSlug ? byName.get(targetSlug) : undefined;
              return (
                <button
                  key={`${sc.label}-${sc.link_to}`}
                  type="button"
                  disabled={!targetSlug}
                  data-countimo-action={`open_shortcut_${targetSlug ?? toSlugFallback(sc.link_to)}`}
                  onClick={() => {
                    if (targetSlug) onOpenDoctype(targetSlug);
                  }}
                  className="text-left p-3 rounded-[12px] cursor-pointer transition-colors hover:bg-[var(--bg-subtle)] disabled:opacity-50"
                  style={{
                    backgroundColor: "var(--bg-surface)",
                    border: "1px solid var(--border-default)",
                  }}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span
                      className="font-semibold text-[12.5px]"
                      style={{ color: "var(--text-primary)" }}
                    >
                      {sc.label_id}
                    </span>
                    <ArrowRight size={14} className="text-brand-500 dark:text-brand-400" />
                  </div>
                  <div className="text-[11px] mt-1" style={{ color: "var(--text-muted)" }}>
                    {entry ? `${entry.field_count} field • ${entry.kind}` : sc.shortcut_type}
                  </div>
                </button>
              );
            })}
          </div>
        </section>
      )}

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
        {cards.map((card) => (
          <section key={card.title} className="countimo-card p-4 flex flex-col gap-2.5">
            <div className="flex items-center gap-2 font-semibold text-[13.5px]">
              <FolderKanban size={16} className="text-brand-500 dark:text-brand-400" />
              <span>{card.title}</span>
            </div>
            <div className="flex flex-col gap-1">
              {card.links.map((lnk) => {
                const targetSlug = resolveSlug(lnk.link_to);
                const disabled = !targetSlug && lnk.link_type === "DocType";
                return (
                  <button
                    key={`${card.title}-${lnk.label}-${lnk.link_to ?? ""}`}
                    type="button"
                    disabled={disabled || !targetSlug}
                    data-countimo-action={`open_workspace_link_${targetSlug ?? toSlugFallback(lnk.label)}`}
                    onClick={() => {
                      if (targetSlug) onOpenDoctype(targetSlug);
                    }}
                    className="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-[8px] border-0 bg-transparent text-left text-[12.5px] cursor-pointer hover:bg-[var(--bg-subtle)] disabled:opacity-55 disabled:cursor-default"
                    style={{ color: "var(--text-primary)" }}
                  >
                    <span className="truncate">{lnk.label_id}</span>
                    <span className="inline-flex items-center gap-1 shrink-0 text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                      {lnk.is_query_report && <FileSpreadsheet size={12} />}
                      {targetSlug ? "Buka" : lnk.link_type ?? "Tautan"}
                    </span>
                  </button>
                );
              })}
            </div>
          </section>
        ))}
      </div>
    </div>
  );
}
