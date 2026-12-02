import type { SafeExpr, ValueRef } from "./types";

export type ExprKind = "visibility" | "mandatory" | "read_only";

export interface EvalContext {
  doc: Record<string, unknown>;
  parent?: Record<string, unknown>;
  parentDoctype?: string;
  isLocal: boolean;
  docstatus: number;
  currentUser?: string;
}

function resolveValueRef(ref: ValueRef, ctx: EvalContext): unknown {
  switch (ref.kind) {
    case "doc":
      return ctx.doc[ref.field] ?? null;
    case "parent":
      return ctx.parent?.[ref.field] ?? null;
    case "is_local":
      return ctx.isLocal;
    case "docstatus":
      return ctx.docstatus;
    case "parent_doctype":
      return ctx.parentDoctype ?? null;
    case "session_user":
      return ctx.currentUser ?? null;
    case "len": {
      const inner = resolveValueRef(ref.target, ctx);
      if (Array.isArray(inner) || typeof inner === "string") {
        return inner.length;
      }
      if (inner && typeof inner === "object") {
        return Object.keys(inner).length;
      }
      return 0;
    }
    case "int_coerce":
      return Math.trunc(toNumber(resolveValueRef(ref.target, ctx)));
    case "float_coerce":
      return toNumber(resolveValueRef(ref.target, ctx));
    case "lit":
      return ref.value;
  }
}

function isTruthy(val: unknown): boolean {
  if (val === null || val === undefined) return false;
  if (typeof val === "boolean") return val;
  if (typeof val === "number") return val !== 0 && !Number.isNaN(val);
  if (typeof val === "string") return val.length > 0;
  if (Array.isArray(val)) return val.length > 0;
  if (typeof val === "object") return Object.keys(val).length > 0;
  return false;
}

function toNumber(val: unknown): number {
  if (val === null || val === undefined) return 0;
  if (typeof val === "boolean") return val ? 1 : 0;
  if (typeof val === "number") return Number.isFinite(val) ? val : 0;
  if (typeof val === "string") {
    const trimmed = val.trim();
    if (!trimmed) return 0;
    const parsed = Number(trimmed);
    return Number.isFinite(parsed) ? parsed : 0;
  }
  return 0;
}

function asNumericOpt(val: unknown): number | null {
  if (typeof val === "number") return Number.isFinite(val) ? val : null;
  if (typeof val === "boolean") return val ? 1 : 0;
  if (typeof val === "string") {
    const trimmed = val.trim();
    if (!trimmed) return null;
    const parsed = Number(trimmed);
    return Number.isFinite(parsed) ? parsed : null;
  }
  return null;
}

function looseEq(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if ((a === null || a === undefined) && b === "") return true;
  if ((b === null || b === undefined) && a === "") return true;
  if (
    typeof a === "boolean" ||
    typeof b === "boolean" ||
    typeof a === "number" ||
    typeof b === "number"
  ) {
    const na = asNumericOpt(a);
    const nb = asNumericOpt(b);
    if (na !== null && nb !== null) {
      return Math.abs(na - nb) < 1e-12;
    }
    return false;
  }
  return false;
}

/**
 * Deterministic SafeExpr AST evaluator (100% symmetric with Rust `countimo-metadata::SafeExpr`,
 * zero `eval()` or `new Function()`).
 */
export function evaluateSafeExpr(
  expr: SafeExpr | null | undefined,
  kind: ExprKind,
  ctx: EvalContext,
): boolean {
  if (!expr) {
    return kind === "visibility";
  }
  switch (expr.op) {
    case "and":
      return expr.args.every((arg) => evaluateSafeExpr(arg, kind, ctx));
    case "or":
      return expr.args.some((arg) => evaluateSafeExpr(arg, kind, ctx));
    case "not":
      return !evaluateSafeExpr(expr.arg, kind, ctx);
    case "truthy":
      return isTruthy(resolveValueRef(expr.target, ctx));
    case "eq":
      return looseEq(resolveValueRef(expr.left, ctx), resolveValueRef(expr.right, ctx));
    case "ne":
      return !looseEq(resolveValueRef(expr.left, ctx), resolveValueRef(expr.right, ctx));
    case "gt":
      return toNumber(resolveValueRef(expr.left, ctx)) > toNumber(resolveValueRef(expr.right, ctx));
    case "lt":
      return toNumber(resolveValueRef(expr.left, ctx)) < toNumber(resolveValueRef(expr.right, ctx));
    case "gte":
      return toNumber(resolveValueRef(expr.left, ctx)) >= toNumber(resolveValueRef(expr.right, ctx));
    case "lte":
      return toNumber(resolveValueRef(expr.left, ctx)) <= toNumber(resolveValueRef(expr.right, ctx));
    case "in": {
      const needle = resolveValueRef(expr.needle, ctx);
      return expr.haystack.some((item) => looseEq(needle, item));
    }
    case "not_in": {
      const needle = resolveValueRef(expr.needle, ctx);
      return !expr.haystack.some((item) => looseEq(needle, item));
    }
    case "every_not_truthy": {
      const rows = ctx.doc[expr.table];
      if (!Array.isArray(rows)) return true;
      return rows.every((row) => {
        if (!row || typeof row !== "object") return true;
        return !isTruthy((row as Record<string, unknown>)[expr.field]);
      });
    }
    case "unsupported_hook":
      return kind === "visibility";
  }
}
