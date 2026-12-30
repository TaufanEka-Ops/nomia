import { ArrowRight, Monitor, Server } from "lucide-react";
import type { MachineRole } from "./AuthContext";

export function SetupRoleWizard({
  onSelectRole,
}: {
  onSelectRole: (role: MachineRole) => void;
}) {
  return (
    <div className="w-full max-w-[420px] mx-auto space-y-6">
      <div className="space-y-2">
        <span className="inline-flex items-center px-3 py-1 rounded-full text-[11px] font-semibold bg-[#DCEBFA] text-[#1D4567] dark:bg-[#7CC4FA]/20 dark:text-[#7CC4FA]">
          Pengaturan Awal
        </span>
        <h2 className="m-0 text-[30px] font-medium tracking-[-0.03em] text-gray-900 dark:text-white">
          Pilih Peran Komputer
        </h2>
        <p className="m-0 text-[13.5px] text-gray-500 dark:text-gray-400">
          Tentukan apakah komputer ini berfungsi sebagai pusat data utama atau komputer kerja kasir/staf.
        </p>
      </div>

      <div className="space-y-3">
        <button
          type="button"
          onClick={() => onSelectRole("server")}
          data-testid="choose-role-server"
          className="w-full text-left p-5 rounded-2xl border border-white/80 dark:border-white/12 bg-white/70 dark:bg-white/[0.05] backdrop-blur-md hover:border-[#5CA4E4] dark:hover:border-[#7CC4FA]/60 hover:bg-white/90 dark:hover:bg-white/[0.09] transition-all cursor-pointer group shadow-xs"
        >
          <div className="flex items-start gap-4">
            <div className="w-11 h-11 shrink-0 rounded-xl bg-[#182B40] text-[#7CC4FA] flex items-center justify-center">
              <Server size={20} />
            </div>
            <div className="flex-1 min-w-0">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[15px] font-semibold text-gray-900 dark:text-white">
                  Komputer Server (Utama)
                </span>
                <ArrowRight
                  size={16}
                  className="text-gray-400 group-hover:text-[#2E6B9E] dark:group-hover:text-[#7CC4FA] group-hover:translate-x-0.5 transition-all"
                />
              </div>
              <p className="m-0 mt-1 text-[12.5px] leading-relaxed text-gray-500 dark:text-gray-400">
                Menyimpan data usaha &amp; mengelola akun staf. Masuk pertama memakai Kode Lisensi Server dan PIN Keamanan 6-Digit.
              </p>
            </div>
          </div>
        </button>

        <button
          type="button"
          onClick={() => onSelectRole("client")}
          data-testid="choose-role-client"
          className="w-full text-left p-5 rounded-2xl border border-white/80 dark:border-white/12 bg-white/70 dark:bg-white/[0.05] backdrop-blur-md hover:border-[#5CA4E4] dark:hover:border-[#7CC4FA]/60 hover:bg-white/90 dark:hover:bg-white/[0.09] transition-all cursor-pointer group shadow-xs"
        >
          <div className="flex items-start gap-4">
            <div
              className="w-11 h-11 shrink-0 rounded-xl text-[#102538] flex items-center justify-center"
              style={{ background: "linear-gradient(135deg, #7CC4FA 0%, #DCEBFA 100%)" }}
            >
              <Monitor size={20} />
            </div>
            <div className="flex-1 min-w-0">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[15px] font-semibold text-gray-900 dark:text-white">
                  Komputer Klien (Staf / Kasir)
                </span>
                <ArrowRight
                  size={16}
                  className="text-gray-400 group-hover:text-[#2E6B9E] dark:group-hover:text-[#7CC4FA] group-hover:translate-x-0.5 transition-all"
                />
              </div>
              <p className="m-0 mt-1 text-[12.5px] leading-relaxed text-gray-500 dark:text-gray-400">
                Terhubung ke Komputer Server yang sudah aktif memakai Kode Registrasi (CT-XXXX-XXXX) dari Admin Server.
              </p>
            </div>
          </div>
        </button>
      </div>

      <p className="m-0 text-[12px] text-center text-gray-500 dark:text-gray-400">
        Pilihan ini disimpan di komputer ini dan dapat diganti kapan saja dari halaman masuk.
      </p>
    </div>
  );
}
