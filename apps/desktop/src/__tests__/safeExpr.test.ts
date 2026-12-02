import { describe, expect, it } from "vitest";
import { evaluateSafeExpr, type EvalContext } from "../engine/safeExpr";
import type { SafeExpr } from "../engine/types";

describe("SafeExpr evaluator symmetry with Rust countimo-metadata", () => {
  const ctx: EvalContext = {
    doc: {
      payment_type: "Receive",
      party_type: "Customer",
      write_off_amount: "0.00",
      owner_name: "budi@umkm.id",
      items: [
        { item_code: "KAIN-01", dn_detail: null },
        { item_code: "BENANG-01", dn_detail: "" },
      ],
    },
    parent: { update_stock: 1 },
    parentDoctype: "Sales Invoice",
    isLocal: false,
    docstatus: 0,
    currentUser: "budi@umkm.id",
  };

  it("evaluates in, truthy, numeric coercion, parent, every_not_truthy, len, and session_user", () => {
    const exprIn: SafeExpr = {
      op: "and",
      args: [
        {
          op: "in",
          needle: { kind: "doc", field: "payment_type" },
          haystack: ["Receive", "Pay"],
        },
        { op: "truthy", target: { kind: "doc", field: "party_type" } },
      ],
    };
    expect(evaluateSafeExpr(exprIn, "visibility", ctx)).toBe(true);

    const exprNonZero: SafeExpr = {
      op: "ne",
      left: { kind: "float_coerce", target: { kind: "doc", field: "write_off_amount" } },
      right: { kind: "lit", value: 0 },
    };
    expect(evaluateSafeExpr(exprNonZero, "visibility", ctx)).toBe(false);

    const exprParent: SafeExpr = {
      op: "eq",
      left: { kind: "parent", field: "update_stock" },
      right: { kind: "lit", value: 1 },
    };
    expect(evaluateSafeExpr(exprParent, "visibility", ctx)).toBe(true);

    const exprEvery: SafeExpr = {
      op: "every_not_truthy",
      table: "items",
      field: "dn_detail",
    };
    expect(evaluateSafeExpr(exprEvery, "visibility", ctx)).toBe(true);

    const exprLenUser: SafeExpr = {
      op: "and",
      args: [
        {
          op: "eq",
          left: { kind: "doc", field: "owner_name" },
          right: { kind: "session_user" },
        },
        {
          op: "gt",
          left: { kind: "len", target: { kind: "doc", field: "items" } },
          right: { kind: "lit", value: 0 },
        },
      ],
    };
    expect(evaluateSafeExpr(exprLenUser, "visibility", ctx)).toBe(true);
  });

  it("applies fail-open visibility and fail-safe mandatory/read_only for unsupported_hook", () => {
    const hook: SafeExpr = { op: "unsupported_hook", reason: "fase 2" };
    expect(evaluateSafeExpr(hook, "visibility", ctx)).toBe(true);
    expect(evaluateSafeExpr(hook, "mandatory", ctx)).toBe(false);
    expect(evaluateSafeExpr(hook, "read_only", ctx)).toBe(false);
  });
});
