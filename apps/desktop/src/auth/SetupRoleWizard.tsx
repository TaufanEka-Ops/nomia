import { ArrowRight, Monitor, Server } from "lucide-react";
import type { MachineRole } from "./AuthContext";

export function SetupRoleWizard({
  onSelectRole,
}: {
  onSelectRole: (role: MachineRole) => void;
}) {
  return (
    <div className="w-full max-w-[480px] mx-auto space-y-6">
      <div className="space-y-1.5">
        <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium bg-brand-50 dark:bg-brand-500/15 text-brand-600 dark:text-brand-400">
          Pengaturan Awal
        </span>
        <h2 className="m-0 text-[28px] font-bold tracking-tight text-gray-900 dark:text-white">
          Pilih Peran Komputer Ini
        </h2>
        <p className="m-0 text-[14px] text-gray-500 dark:text-gray-400">
          Tentukan apakah komputer ini berfungsi sebagai pusat data utama atau komputer kerja kasir/staf.
        </p>
      </div>

      <div className="space-y-3">
        <button
          type="button"
          onClick={() => onSelectRole("server")}
          data-testid="choose-role-server"
          className="w-full text-left p-5 rounded-2xl border border-gray-200 dark:border-gray-800 bg-white dark:bg-white/[0.03] hover:border-brand-400 dark:hover:border-brand-500/60 hover:bg-brand-50/40 dark:hover:bg-brand-500/10 transition-all cursor-pointer group"
        >
          <div className="flex items-start gap-4">
            <div className="w-11 h-11 shrink-0 rounded-xl bg-brand-50 dark:bg-brand-500/15 text-brand-600 dark:text-brand-400 flex items-center justify-center">
              <Server size={22} />
            </div>
            <div className="flex-1 min-w-0">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[15.5px] font-semibold text-gray-900 dark:text-white">
                  Komputer Server (Utama)
                </span>
                <ArrowRight
                  size={16}
                  className="text-gray-400 group-hover:text-brand-500 group-hover:translate-x-0.5 transition-all"
                />
              </div>
              <p className="m-0 mt-1 text-[13px] leading-relaxed text-gray-500 dark:text-gray-400">
                Menyimpan data usaha &amp; mengelola akun staf. Masuk pertama memakai Kode Lisensi Server dan PIN Keamanan 6-Digit.
              </p>
            </div>
          </div>
        </button>

        <button
          type="button"
          onClick={() => onSelectRole("client")}
          data-testid="choose-role-client"
          className="w-full text-left p-5 rounded-2xl border border-gray-200 dark:border-gray-800 bg-white dark:bg-white/[0.03] hover:border-brand-400 dark:hover:border-brand-500/60 hover:bg-brand-50/40 dark:hover:bg-brand-500/10 transition-all cursor-pointer group"
        >
          <div className="flex items-start gap-4">
            <div className="w-11 h-11 shrink-0 rounded-xl bg-emerald-50 dark:bg-emerald-500/15 text-emerald-600 dark:text-emerald-400 flex items-center justify-center">
              <Monitor size={22} />
            </div>
            <div className="flex-1 min-w-0">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[15.5px] font-semibold text-gray-900 dark:text-white">
                  Komputer Klien (Staf / Kasir)
                </span>
                <ArrowRight
                  size={16}
                  className="text-gray-400 group-hover:text-brand-500 group-hover:translate-x-0.5 transition-all"
                />
              </div>
              <p className="m-0 mt-1 text-[13px] leading-relaxed text-gray-500 dark:text-gray-400">
                Terhubung ke Komputer Server yang sudah aktif memakai Kode Registrasi (CT-XXXX-XXXX) dari Admin Server.
              </p>
            </div>
          </div>
        </button>
      </div>

      <p className="m-0 text-[12px] text-center text-gray-400 dark:text-gray-500">
        Pilihan ini disimpan di komputer ini dan dapat diganti kapan saja dari halaman masuk.
      </p>
    </div>
  );
}
