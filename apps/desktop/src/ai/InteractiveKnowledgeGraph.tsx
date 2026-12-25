import { useEffect, useRef, useState } from "react";
import { Minus, Plus, RotateCcw } from "lucide-react";
import type { AgentGraphEdge, AgentGraphNode } from "../engine/apiClient";

const NODE_COLORS: Record<string, { fill: string; stroke: string; glow: string }> = {
  skill: { fill: "#10b981", stroke: "#047857", glow: "rgba(16,185,129,0.45)" },
  memory: { fill: "#6366f1", stroke: "#4338ca", glow: "rgba(99,102,241,0.45)" },
  pending: { fill: "#f59e0b", stroke: "#b45309", glow: "rgba(245,158,11,0.5)" },
  mcp: { fill: "#0ea5e9", stroke: "#0369a1", glow: "rgba(14,165,233,0.45)" },
};

interface SimNode {
  id: string;
  x: number;
  y: number;
  vx: number;
  vy: number;
  pinned?: boolean;
}

interface InteractiveKnowledgeGraphProps {
  nodes: AgentGraphNode[];
  edges: AgentGraphEdge[];
  selectedNodeId: string | null;
  onSelectNode: (id: string | null) => void;
}

const WIDTH = 680;
const HEIGHT = 420;

export function InteractiveKnowledgeGraph({
  nodes,
  edges,
  selectedNodeId,
  onSelectNode,
}: InteractiveKnowledgeGraphProps) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const simRef = useRef<Map<string, SimNode>>(new Map());
  const [, setTick] = useState(0);
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const [zoom, setZoom] = useState(1);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const dragRef = useRef<
    | { mode: "node"; id: string; moved: boolean }
    | { mode: "pan"; startX: number; startY: number; origX: number; origY: number }
    | null
  >(null);

  // Initialize positions smoothly when nodes change
  useEffect(() => {
    const map = simRef.current;
    const activeIds = new Set(nodes.map((n) => n.id));
    for (const key of Array.from(map.keys())) {
      if (!activeIds.has(key)) map.delete(key);
    }
    const cx = WIDTH / 2;
    const cy = HEIGHT / 2;
    nodes.forEach((n, i) => {
      if (!map.has(n.id)) {
        const angle = (2 * Math.PI * i) / Math.max(nodes.length, 1) - Math.PI / 2;
        const r = n.kind === "memory" ? 72 : n.kind === "skill" ? 136 : 185;
        map.set(n.id, {
          id: n.id,
          x: cx + r * Math.cos(angle),
          y: cy + r * Math.sin(angle),
          vx: 0,
          vy: 0,
        });
      }
    });
    setTick((t) => t + 1);
  }, [nodes]);

  // Force-directed animation loop (spring attraction + repulsion + damping)
  useEffect(() => {
    if (nodes.length === 0) return;
    let rafId = 0;
    let frames = 0;

    const step = () => {
      const map = simRef.current;
      const list = Array.from(map.values());
      const cx = WIDTH / 2;
      const cy = HEIGHT / 2;

      // Center gravity + pairwise repulsion
      for (let i = 0; i < list.length; i += 1) {
        const a = list[i];
        if (!a.pinned) {
          a.vx += (cx - a.x) * 0.004;
          a.vy += (cy - a.y) * 0.004;
        }
        for (let j = i + 1; j < list.length; j += 1) {
          const b = list[j];
          const dx = b.x - a.x;
          const dy = b.y - a.y;
          const distSq = dx * dx + dy * dy + 16;
          const dist = Math.sqrt(distSq);
          const force = Math.min(2600 / distSq, 4.5);
          const fx = (dx / dist) * force;
          const fy = (dy / dist) * force;
          if (!a.pinned) {
            a.vx -= fx;
            a.vy -= fy;
          }
          if (!b.pinned) {
            b.vx += fx;
            b.vy += fy;
          }
        }
      }

      // Edge spring attraction
      for (const edge of edges) {
        const s = map.get(edge.source);
        const t = map.get(edge.target);
        if (!s || !t) continue;
        const dx = t.x - s.x;
        const dy = t.y - s.y;
        const dist = Math.sqrt(dx * dx + dy * dy) || 1;
        const targetDist = 115;
        const pull = (dist - targetDist) * 0.012;
        const fx = (dx / dist) * pull;
        const fy = (dy / dist) * pull;
        if (!s.pinned) {
          s.vx += fx;
          s.vy += fy;
        }
        if (!t.pinned) {
          t.vx -= fx;
          t.vy -= fy;
        }
      }

      let energy = 0;
      for (const n of list) {
        if (n.pinned) {
          n.vx = 0;
          n.vy = 0;
          continue;
        }
        n.vx *= 0.82;
        n.vy *= 0.82;
        n.x = Math.max(42, Math.min(WIDTH - 42, n.x + n.vx));
        n.y = Math.max(36, Math.min(HEIGHT - 44, n.y + n.vy));
        energy += Math.abs(n.vx) + Math.abs(n.vy);
      }

      setTick((t) => t + 1);
      frames += 1;
      // Keep animating while dragging or until settled cleanly
      if (dragRef.current?.mode === "node" || energy > 0.25 || frames < 16) {
        rafId = window.requestAnimationFrame(step);
      }
    };

    rafId = window.requestAnimationFrame(step);
    return () => window.cancelAnimationFrame(rafId);
  }, [nodes, edges, hoveredId, selectedNodeId]);

  const toGraphCoords = (clientX: number, clientY: number) => {
    const svg = svgRef.current;
    if (!svg) return { x: WIDTH / 2, y: HEIGHT / 2 };
    const rect = svg.getBoundingClientRect();
    const sx = ((clientX - rect.left) / rect.width) * WIDTH;
    const sy = ((clientY - rect.top) / rect.height) * HEIGHT;
    return {
      x: (sx - WIDTH / 2 - pan.x) / zoom + WIDTH / 2,
      y: (sy - HEIGHT / 2 - pan.y) / zoom + HEIGHT / 2,
    };
  };

  const handleNodePointerDown = (e: React.PointerEvent, id: string) => {
    e.stopPropagation();
    const sim = simRef.current.get(id);
    if (sim) sim.pinned = true;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    dragRef.current = { mode: "node", id, moved: false };
    setTick((t) => t + 1);
  };

  const handleBgPointerDown = (e: React.PointerEvent) => {
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    dragRef.current = {
      mode: "pan",
      startX: e.clientX,
      startY: e.clientY,
      origX: pan.x,
      origY: pan.y,
    };
  };

  const handlePointerMove = (e: React.PointerEvent) => {
    const d = dragRef.current;
    if (!d) return;
    if (d.mode === "node") {
      const sim = simRef.current.get(d.id);
      if (!sim) return;
      const pos = toGraphCoords(e.clientX, e.clientY);
      sim.x = pos.x;
      sim.y = pos.y;
      sim.vx = 0;
      sim.vy = 0;
      d.moved = true;
      setTick((t) => t + 1);
    } else {
      const svg = svgRef.current;
      const scaleX = svg ? WIDTH / svg.getBoundingClientRect().width : 1;
      const scaleY = svg ? HEIGHT / svg.getBoundingClientRect().height : 1;
      setPan({
        x: d.origX + (e.clientX - d.startX) * scaleX,
        y: d.origY + (e.clientY - d.startY) * scaleY,
      });
    }
  };

  const handlePointerUp = () => {
    const d = dragRef.current;
    if (!d) return;
    if (d.mode === "node") {
      const sim = simRef.current.get(d.id);
      if (sim) sim.pinned = false;
      if (!d.moved) {
        onSelectNode(selectedNodeId === d.id ? null : d.id);
      }
    }
    dragRef.current = null;
    setTick((t) => t + 1);
  };

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    setZoom((z) => Math.max(0.55, Math.min(2.2, Number((z + (e.deltaY < 0 ? 0.12 : -0.12)).toFixed(2)))));
  };

  const focusId = hoveredId ?? selectedNodeId;
  const connected = new Set<string>();
  if (focusId) {
    connected.add(focusId);
    for (const edge of edges) {
      if (edge.source === focusId) connected.add(edge.target);
      if (edge.target === focusId) connected.add(edge.source);
    }
  }

  return (
    <div className="relative rounded-xl border overflow-hidden bg-slate-950" style={{ borderColor: "var(--border-default)" }}>
      {/* Zoom controls */}
      <div className="absolute right-2.5 top-2.5 z-10 flex items-center gap-1 bg-slate-900/85 border border-slate-700 rounded-lg p-1 text-slate-200">
        <button
          type="button"
          onClick={() => setZoom((z) => Math.min(2.2, Number((z + 0.15).toFixed(2))))}
          className="p-1 rounded hover:bg-slate-700 cursor-pointer"
          aria-label="Zoom in"
        >
          <Plus size={12} />
        </button>
        <button
          type="button"
          onClick={() => setZoom((z) => Math.max(0.55, Number((z - 0.15).toFixed(2))))}
          className="p-1 rounded hover:bg-slate-700 cursor-pointer"
          aria-label="Zoom out"
        >
          <Minus size={12} />
        </button>
        <button
          type="button"
          onClick={() => {
            setZoom(1);
            setPan({ x: 0, y: 0 });
          }}
          className="p-1 rounded hover:bg-slate-700 cursor-pointer"
          aria-label="Reset zoom"
        >
          <RotateCcw size={12} />
        </button>
      </div>
      <div className="absolute left-3 bottom-2 z-10 text-[10px] text-slate-400 pointer-events-none">
        Drag node untuk memindah • Drag latar untuk geser • Scroll untuk zoom
      </div>

      <svg
        ref={svgRef}
        viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
        className="w-full h-[380px] block cursor-grab active:cursor-grabbing select-none touch-none"
        data-countimo-knowledge-graph
        onPointerDown={handleBgPointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerLeave={handlePointerUp}
        onWheel={handleWheel}
      >
        <g transform={`translate(${WIDTH / 2 + pan.x}, ${HEIGHT / 2 + pan.y}) scale(${zoom}) translate(${-WIDTH / 2}, ${-HEIGHT / 2})`}>
          {edges.map((edge, idx) => {
            const s = simRef.current.get(edge.source);
            const t = simRef.current.get(edge.target);
            if (!s || !t) return null;
            const highlighted =
              focusId !== null && (edge.source === focusId || edge.target === focusId);
            return (
              <g key={`${edge.source}-${edge.target}-${idx}`}>
                <line
                  x1={s.x}
                  y1={s.y}
                  x2={t.x}
                  y2={t.y}
                  stroke={highlighted ? "#a5b4fc" : "#475569"}
                  strokeWidth={highlighted ? 2.2 : 1.1}
                  opacity={focusId && !highlighted ? 0.16 : 0.8}
                />
                {highlighted && (
                  <text
                    x={(s.x + t.x) / 2}
                    y={(s.y + t.y) / 2 - 5}
                    fill="#e2e8f0"
                    fontSize={9}
                    textAnchor="middle"
                  >
                    {edge.relation}
                  </text>
                )}
              </g>
            );
          })}

          {nodes.map((node) => {
            const pos = simRef.current.get(node.id);
            if (!pos) return null;
            const colorKey =
              node.kind === "memory" && node.status === "pending_review"
                ? "pending"
                : node.kind;
            const pal = NODE_COLORS[colorKey] ?? NODE_COLORS.memory;
            const isSel = selectedNodeId === node.id;
            const isHover = hoveredId === node.id;
            const dimmed = focusId !== null && !connected.has(node.id);
            return (
              <g
                key={node.id}
                className="cursor-pointer"
                opacity={dimmed ? 0.25 : node.active || node.status === "pending_review" ? 1 : 0.5}
                onPointerDown={(e) => handleNodePointerDown(e, node.id)}
                onPointerEnter={() => setHoveredId(node.id)}
                onPointerLeave={() => setHoveredId((h) => (h === node.id ? null : h))}
              >
                {(isSel || isHover) && (
                  <circle cx={pos.x} cy={pos.y} r={24} fill={pal.glow} />
                )}
                <circle
                  cx={pos.x}
                  cy={pos.y}
                  r={isSel ? 17 : isHover ? 15 : 12.5}
                  fill={pal.fill}
                  stroke={isSel || isHover ? "#ffffff" : pal.stroke}
                  strokeWidth={isSel ? 2.8 : 1.5}
                />
                <text
                  x={pos.x}
                  y={pos.y + 24}
                  fill={isSel || isHover ? "#ffffff" : "#cbd5e1"}
                  fontSize={isSel || isHover ? 10.5 : 9.2}
                  fontWeight={isSel || isHover ? "600" : "400"}
                  textAnchor="middle"
                >
                  {node.label.length > 24 ? `${node.label.slice(0, 22)}…` : node.label}
                </text>
              </g>
            );
          })}
        </g>
      </svg>
    </div>
  );
}
