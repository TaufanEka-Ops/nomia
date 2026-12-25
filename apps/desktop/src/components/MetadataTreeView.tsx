import { useMemo, useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  Folder,
  FolderOpen,
  FileText,
  GitFork,
  List,
  RefreshCw,
  Search,
} from "lucide-react";
import type { TreeNodeItem } from "../engine/apiClient";
import { TermHint } from "../engine/TermHint";
import type { UiDoctypeSchema } from "../engine/types";

interface MetadataTreeViewProps {
  schema: UiDoctypeSchema;
  nodes: TreeNodeItem[];
  loading: boolean;
  error: string | null;
  onRefresh: () => void;
  onOpenNode: (docName: string) => void;
  onCreateChild: (
    parentName: string | null,
    payload: { name?: string; title?: string; is_group: boolean },
  ) => Promise<void>;
  onMoveNode: (nodeName: string, newParent: string | null) => Promise<void>;
  onRebuildTree: () => Promise<void>;
  onSwitchToList?: () => void;
  onAskAi: (topic: string) => void;
}

interface TreeBranch {
  node: TreeNodeItem;
  children: TreeBranch[];
}

interface TreeCopy {
  title: string;
  subtitle: string;
  addButton: string;
  emptyState: string;
  newRootTitle: string;
}

function resolveTreeCopy(schema: UiDoctypeSchema): TreeCopy {
  switch (schema.slug) {
    case "employee":
      return {
        title: "Struktur & Daftar Karyawan",
        subtitle: "Kelola data karyawan dan struktur atasan-bawahan (opsional).",
        addButton: "+ Tambah Karyawan",
        emptyState:
          "Belum ada data karyawan. Klik '+ Tambah Karyawan' untuk menambahkan karyawan pertama.",
        newRootTitle: "Tambah Karyawan Baru",
      };
    case "department":
      return {
        title: "Struktur Departemen",
        subtitle: "Kelola departemen dan struktur organisasinya (opsional).",
        addButton: "+ Tambah Departemen",
        emptyState:
          "Belum ada data departemen. Klik '+ Tambah Departemen' untuk menambahkan departemen pertama.",
        newRootTitle: "Tambah Departemen Baru",
      };
    case "account":
      return {
        title: "Bagan Akun (COA)",
        subtitle: "Kelola daftar akun dan struktur bagan akun (COA).",
        addButton: "+ Tambah Akun Induk",
        emptyState:
          "Belum ada akun. Klik '+ Tambah Akun Induk' untuk membuat akun akar pertama.",
        newRootTitle: "Tambah Akun Induk Baru",
      };
    case "cost_center":
      return {
        title: "Pusat Biaya",
        subtitle: "Kelola pusat biaya dan struktur organisasinya (opsional).",
        addButton: "+ Tambah Pusat Biaya",
        emptyState:
          "Belum ada pusat biaya. Klik '+ Tambah Pusat Biaya' untuk menambahkan pusat biaya pertama.",
        newRootTitle: "Tambah Pusat Biaya Baru",
      };
    default:
      return {
        title: `Struktur ${schema.label_id}`,
        subtitle:
          "Struktur Nested-Set (`lft`/`rgt`) dengan penguncian transaksi aman dan deteksi siklus.",
        addButton: "Tambah Induk Baru",
        emptyState: `Belum ada node ${schema.label_id}. Klik "Tambah Induk Baru" untuk membuat akar pohon.`,
        newRootTitle: "Tambah Node Induk Baru",
      };
  }
}

export function MetadataTreeView({
  schema,
  nodes,
  loading,
  error,
  onRefresh,
  onOpenNode,
  onCreateChild,
  onMoveNode,
  onRebuildTree,
  onSwitchToList,
  onAskAi,
}: MetadataTreeViewProps) {
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set());
  const [collapsedRoots, setCollapsedRoots] = useState<Set<string>>(() => new Set());
  const [searchQuery, setSearchQuery] = useState("");
  const [newParent, setNewParent] = useState<string | null | undefined>(undefined);
  const [newNodeName, setNewNodeName] = useState("");
  const [newNodeIsGroup, setNewNodeIsGroup] = useState(false);
  const [movingNode, setMovingNode] = useState<string | null>(null);
  const [moveTargetParent, setMoveTargetParent] = useState<string>("");
  const [busy, setBusy] = useState(false);
  const treeCopy = useMemo(() => resolveTreeCopy(schema), [schema]);

  const treeRoots = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    const filtered = q
      ? nodes.filter(
          (n) =>
            n.name.toLowerCase().includes(q) || n.title.toLowerCase().includes(q),
        )
      : nodes;

    const byName = new Set(filtered.map((n) => n.name));
    const childMap = new Map<string | null, TreeNodeItem[]>();
    for (const n of filtered) {
      const parentKey = n.parent && byName.has(n.parent) ? n.parent : null;
      const arr = childMap.get(parentKey) ?? [];
      arr.push(n);
      childMap.set(parentKey, arr);
    }

    const buildBranch = (item: TreeNodeItem): TreeBranch => {
      const kids = (childMap.get(item.name) ?? []).sort((a, b) => a.lft - b.lft);
      return { node: item, children: kids.map(buildBranch) };
    };

    return (childMap.get(null) ?? [])
      .sort((a, b) => a.lft - b.lft)
      .map(buildBranch);
  }, [nodes, searchQuery]);

  const toggleExpand = (name: string, depth: number) => {
    if (depth === 0) {
      setCollapsedRoots((prev) => {
        const next = new Set(prev);
        if (next.has(name)) {
          next.delete(name);
        } else {
          next.add(name);
        }
        return next;
      });
      return;
    }
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(name)) {
        next.delete(name);
      } else {
        next.add(name);
      }
      return next;
    });
  };

  const handleSubmitNew = async () => {
    const trimmed = newNodeName.trim();
    if (!trimmed) return;
    setBusy(true);
    try {
      await onCreateChild(newParent ?? null, {
        name: trimmed,
        title: trimmed,
        is_group: newNodeIsGroup,
      });
      setNewParent(undefined);
      setNewNodeName("");
      setNewNodeIsGroup(false);
    } finally {
      setBusy(false);
    }
  };

  const handleConfirmMove = async () => {
    if (!movingNode) return;
    setBusy(true);
    try {
      await onMoveNode(movingNode, moveTargetParent.trim() || null);
      setMovingNode(null);
      setMoveTargetParent("");
    } finally {
      setBusy(false);
    }
  };

  const renderBranch = (branch: TreeBranch, depth: number) => {
    const { node, children } = branch;
    const isExpanded =
      searchQuery.trim().length > 0 ||
      (depth === 0 ? !collapsedRoots.has(node.name) : expanded.has(node.name));
    const hasKids = children.length > 0 || node.is_group;

    return (
      <div key={node.name} data-countimo-tree-node={node.name}>
        <div
          className="flex items-center justify-between gap-2 px-3 py-2 rounded-[10px] hover:bg-[var(--bg-subtle)] transition-colors"
          style={{ paddingLeft: `${12 + depth * 22}px` }}
        >
          <div className="flex items-center gap-2 min-w-0">
            {hasKids ? (
              <button
                type="button"
                aria-label={isExpanded ? `Tutup ${node.name}` : `Buka ${node.name}`}
                onClick={() => toggleExpand(node.name, depth)}
                className="p-0.5 border-0 bg-transparent cursor-pointer"
                style={{ color: "var(--text-muted)" }}
              >
                {isExpanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
              </button>
            ) : (
              <span className="w-4" />
            )}

            {node.is_group ? (
              isExpanded ? (
                <FolderOpen size={16} className="text-brand-500 dark:text-brand-400" />
              ) : (
                <Folder size={16} className="text-brand-500 dark:text-brand-400" />
              )
            ) : (
              <FileText size={14} style={{ color: "var(--text-secondary)" }} />
            )}

            <button
              type="button"
              onClick={() => onOpenNode(node.name)}
              className="border-0 bg-transparent p-0 text-left cursor-pointer truncate font-medium text-[12.5px]"
              style={{ color: "var(--text-primary)" }}
            >
              {node.title || node.name}
            </button>

            <span
              className="text-[10.5px] tabular-nums px-1.5 py-0.5 rounded"
              style={{ backgroundColor: "var(--bg-muted)", color: "var(--text-muted)" }}
            >
              {node.lft}..{node.rgt}
            </span>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <button
              type="button"
              data-countimo-action={`add_child_${node.name}`}
              onClick={() => {
                setNewParent(node.name);
                setNewNodeName("");
              }}
              className="px-2 py-1 rounded-full text-[11px] cursor-pointer"
              style={{
                backgroundColor: "var(--bg-surface)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              + Anak
            </button>
            <button
              type="button"
              data-countimo-action={`move_node_${node.name}`}
              onClick={() => {
                setMovingNode(node.name);
                setMoveTargetParent(node.parent ?? "");
              }}
              className="px-2 py-1 rounded-full text-[11px] cursor-pointer"
              style={{
                backgroundColor: "var(--bg-surface)",
                border: "1px solid var(--border-default)",
                color: "var(--text-secondary)",
              }}
            >
              Pindah
            </button>
          </div>
        </div>

        {isExpanded && children.length > 0 && (
          <div>{children.map((child) => renderBranch(child, depth + 1))}</div>
        )}
      </div>
    );
  };

  return (
    <div
      data-countimo-route={`/${schema.area_nav}/${schema.slug}/tree`}
      data-countimo-doctype={schema.slug}
      className="flex flex-col gap-4 h-full min-h-0"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <h1
              className="m-0 font-semibold"
              style={{ fontSize: "var(--fs-h1)", color: "var(--text-primary)" }}
            >
              {treeCopy.title}
            </h1>
            <TermHint
              glossaryKey={schema.glossary_key ?? "nested_set_tree"}
              inlineText={schema.summary_hint_id}
              onAskAi={onAskAi}
            />
          </div>
          <p
            className="m-0 mt-0.5"
            style={{ fontSize: "var(--fs-hint)", color: "var(--text-secondary)" }}
          >
            {treeCopy.subtitle}
          </p>
        </div>

        <div className="flex items-center gap-2">
          {onSwitchToList && (
            <button
              type="button"
              onClick={onSwitchToList}
              data-countimo-action="switch_to_list_view"
              className="countimo-btn-secondary inline-flex items-center gap-1.5 h-10 px-3.5 cursor-pointer"
            >
              <List size={14} />
              <span>Tampilan Daftar</span>
            </button>
          )}
          <button
            type="button"
            onClick={() => void onRebuildTree()}
            data-countimo-action={`rebuild_tree_${schema.slug}`}
            className="countimo-btn-secondary inline-flex items-center gap-1.5 h-10 px-3.5 cursor-pointer"
          >
            <GitFork size={14} />
            <span>Susun Ulang Pohon</span>
          </button>
          <button
            type="button"
            onClick={onRefresh}
            className="countimo-btn-secondary inline-flex items-center gap-1.5 h-10 px-3.5 cursor-pointer"
          >
            <RefreshCw size={14} className={loading ? "animate-spin" : ""} />
            <span>Muat Ulang</span>
          </button>
          <button
            type="button"
            onClick={() => {
              setNewParent(null);
              setNewNodeName("");
            }}
            data-countimo-action={`create_root_${schema.slug}`}
            className="countimo-btn-primary inline-flex items-center gap-1.5 h-10 px-4 cursor-pointer"
          >
            <span>{treeCopy.addButton}</span>
          </button>
        </div>
      </div>

      {error && (
        <div
          className="px-3.5 py-2.5 rounded-[10px] text-[12px]"
          style={{
            backgroundColor: "var(--status-danger-soft)",
            color: "var(--status-danger)",
          }}
        >
          {error}
        </div>
      )}

      {newParent !== undefined && (
        <div className="countimo-card p-4 flex flex-wrap items-center gap-3">
          <span className="text-[12.5px] font-semibold">
            {newParent ? `Tambah Sub-Node di bawah "${newParent}"` : treeCopy.newRootTitle}
          </span>
          <input
            type="text"
            value={newNodeName}
            onChange={(e) => setNewNodeName(e.target.value)}
            placeholder={`Nama ${schema.label_id}...`}
            className="px-3 py-1.5 rounded-[8px] text-[12.5px] flex-1 min-w-[200px]"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          />
          <label className="flex items-center gap-1.5 text-[12px]">
            <input
              type="checkbox"
              checked={newNodeIsGroup}
              onChange={(e) => setNewNodeIsGroup(e.target.checked)}
            />
            <span>Grup Induk</span>
          </label>
          <button
            type="button"
            disabled={busy || !newNodeName.trim()}
            onClick={() => void handleSubmitNew()}
            className="countimo-btn-primary px-3.5 py-1.5 border-0 cursor-pointer"
          >
            Simpan Node
          </button>
          <button
            type="button"
            onClick={() => setNewParent(undefined)}
            className="px-3 py-1.5 rounded-full text-[12px] cursor-pointer"
            style={{
              backgroundColor: "var(--bg-surface)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            Batal
          </button>
        </div>
      )}

      {movingNode && (
        <div className="countimo-card p-4 flex flex-wrap items-center gap-3">
          <span className="text-[12.5px] font-semibold">
            Pindahkan &ldquo;{movingNode}&rdquo; ke Induk:
          </span>
          <select
            value={moveTargetParent}
            onChange={(e) => setMoveTargetParent(e.target.value)}
            className="px-3 py-1.5 rounded-[8px] text-[12.5px] min-w-[220px]"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            <option value="">(Jadikan Akar / Root)</option>
            {nodes
              .filter((n) => n.name !== movingNode)
              .map((n) => (
                <option key={n.name} value={n.name}>
                  {n.title || n.name}
                </option>
              ))}
          </select>
          <button
            type="button"
            disabled={busy}
            onClick={() => void handleConfirmMove()}
            className="countimo-btn-primary px-3.5 py-1.5 border-0 cursor-pointer"
          >
            Pindahkan
          </button>
          <button
            type="button"
            onClick={() => setMovingNode(null)}
            className="px-3 py-1.5 rounded-full text-[12px] cursor-pointer"
            style={{
              backgroundColor: "var(--bg-surface)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            Batal
          </button>
        </div>
      )}

      <section className="countimo-card flex-1 flex flex-col min-h-0 overflow-hidden">
        <div
          className="flex items-center justify-between gap-3 px-4 py-3"
          style={{ borderBottom: "1px solid var(--border-hairline)" }}
        >
          <div
            className="flex items-center gap-2 px-3 py-1.5 rounded-[10px] flex-1 max-w-md"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
            }}
          >
            <Search size={14} style={{ color: "var(--text-muted)" }} />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder={`Cari node ${schema.label_id}...`}
              className="border-0 outline-none bg-transparent w-full text-[12.5px]"
              style={{ color: "var(--text-primary)" }}
            />
          </div>
          <span className="text-[11.5px]" style={{ color: "var(--text-muted)" }}>
            Total {nodes.length} node pohon
          </span>
        </div>

        <div className="flex-1 overflow-y-auto p-3">
          {treeRoots.length === 0 ? (
            <div
              className="py-10 text-center text-[12.5px]"
              style={{ color: "var(--text-muted)" }}
            >
              {loading ? "Memuat struktur pohon..." : treeCopy.emptyState}
            </div>
          ) : (
            treeRoots.map((branch) => renderBranch(branch, 0))
          )}
        </div>
      </section>
    </div>
  );
}
