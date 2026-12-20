import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { UpdaterPanel, type UpdaterInvokeFn } from "../components/UpdaterPanel";

describe("UpdaterPanel", () => {
  it("shows the up-to-date message when no update is available", async () => {
    const invokeFn: UpdaterInvokeFn = vi.fn(async (cmd: string) => {
      if (cmd === "check_desktop_update") return null;
      throw new Error(`unexpected command: ${cmd}`);
    }) as UpdaterInvokeFn;

    render(<UpdaterPanel invokeFn={invokeFn} />);
    fireEvent.click(screen.getByRole("button", { name: /Periksa Pembaruan/i }));

    expect(await screen.findByRole("status")).toHaveTextContent(
      "sudah menggunakan versi terbaru",
    );
    expect(invokeFn).toHaveBeenCalledWith("check_desktop_update");
  });

  it("installs a signed update and requests an app restart", async () => {
    const calls: string[] = [];
    const invokeFn: UpdaterInvokeFn = vi.fn(async (cmd: string) => {
      calls.push(cmd);
      if (cmd === "check_desktop_update") {
        return {
          current_version: "0.1.0",
          version: "0.2.0",
          date: "2026-12-20T00:00:00Z",
          body: "Perbaikan penting",
        };
      }
      if (cmd === "install_desktop_update" || cmd === "restart_desktop_app") {
        return undefined;
      }
      throw new Error(`unexpected command: ${cmd}`);
    }) as UpdaterInvokeFn;

    render(<UpdaterPanel invokeFn={invokeFn} />);
    fireEvent.click(screen.getByRole("button", { name: /Periksa Pembaruan/i }));
    expect(await screen.findByText(/Versi 0\.2\.0 tersedia/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /Pasang Pembaruan 0\.2\.0/i }));
    await waitFor(() =>
      expect(calls).toEqual([
        "check_desktop_update",
        "install_desktop_update",
        "restart_desktop_app",
      ]),
    );
    expect(screen.getByRole("status")).toHaveTextContent("Memulai ulang aplikasi");
  });
});
