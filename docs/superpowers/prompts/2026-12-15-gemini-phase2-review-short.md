# Prompt Singkat — Full Evaluasi & Review Fase 2 (Gemini Carbon)

> Salin seluruh isi di bawah ini ke sesi Gemini Carbon yang baru.

---

Kamu adalah Senior Reviewer (Rust, PostgreSQL, ERP/akuntansi, React/TS). Lakukan **full evaluasi & review Fase 2 Countimo**: apa yang sudah dan belum dikerjakan. Read-only — jangan ubah kode, commit, push, switch branch, atau menyentuh `main` (satu-satunya tulisan: catatan memori di Obsidian).

**Aturan keras:**
- **Dilarang memakai sub-agent, agent paralel, atau delegasi.** Kerjakan sendiri, sekuensial.
- Jangan percaya klaim laporan; buktikan dengan git, kode, tes, dan dokumen nyata. Jangan klaim lulus tanpa output segar.
- Ikuti aturan repo (`CLAUDE.md`/`AGENTS.md`/`.agents/rules`), uang pakai `rust_decimal`, tulis lewat `AuthorizedTx` + `ensure_policy`, jangan edit migrasi generated, tes `--offline`, PostgreSQL 16, jangan salin kode GPL/ERPNext. Laporan dalam Bahasa Indonesia.

**Hemat token (pilih cara sendiri yang efisien):**
- graphify dulu (graph di repo utama `graphify-out/`; bisa tertinggal dari HEAD — verifikasi ke kode) + memori Obsidian, sebelum baca file mentah.
- `caveman` untuk eksplorasi; bukti tetap dari command/tes nyata.
- Baca/grep bertarget, batasi output perintah (jangan tempel log/diff utuh), jangan baca ulang file yang sama.
- Tes terfokus saat review; suite penuh cukup sekali di akhir. Laporan akhir padat berbentuk tabel.

**Skill:** panggil semua skill yang relevan sebelum bertindak — minimal `using-superpowers`, `systematic-debugging`, `requesting-code-review`, `receiving-code-review`, `verification-before-completion`, `karpathy-guidelines`, `domain-fintech`, `graphify`; tambah `m0x` Rust / `vercel-react-best-practices` / lain bila relevan. Nilai sendiri kecocokannya.

**Konteks repo (verifikasi ulang):**
- Repo utama: `/home/cyclone/Documents/Antigravity/Countimo Project` — `main` @ `73eb4dd` (20 commit ahead origin, belum push); working tree kotor (`CHANGELOG.md`/`README.md` modified, `docs/superpowers/` dll untracked).
- Worktree: `/home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure` — branch `fase-2-gap-closure` @ `ea82f2d` (16 commit P0–P5 di atas main); sedang checkout `fix/k1-k2-i1` @ `b166b93` (2 commit terakhir: K1/K2/I1 lalu I2/I3/I4) yang belum di-review dan belum di-merge.
- Acuan: `docs/superpowers/plans/2026-12-11-fase-2-gap-closure.md`, `docs/11-Roadmap-Implementasi-dan-Rilis-Desktop.md`, `docs/09-Matriks-Paritas-dan-Ketertelusuran.md`, `CHANGELOG.md`, `README.md`.
- Indikasi belum selesai: hasil review `ea82f2d..b166b93` belum ada, gate penuh pasca-`b166b93` belum tercatat, CHANGELOG/README belum memuat K1–I4, branch belum merge, plan hanya P2 tercentang (P0/P1/P3/P4/P5 masih `[ ]`).

**Yang harus dilakukan:**
1. Verifikasi klaim Fase 2 & gate dengan output nyata: test workspace, Tauri, npm (typecheck/test/build), clippy, codegen check, licenses, smoke 61 Submittable.
2. Review implementasi P0–P5 plus diff `ea82f2d..b166b93`: kebenaran uang/akuntansi, stok & serial/batch, manufaktur/HPP, POS, desktop, keamanan/RLS/policy, kejujuran dokumen.
3. Nilai **sudah vs belum** terhadap roadmap, plan, dan matriks paritas: gap fungsional, cakupan, status branch/merge/uncommitted, drift dokumentasi, utang teknis yang diparkir.
4. Tulis laporan: verdict siap/tidak + ringkasan; tabel verifikasi klaim; status sudah/belum per area dengan bukti `file:line`/tes; temuan (severity, gejala, akar masalah, dampak, fix usulan, tes regresi); prioritas sebelum merge vs backlog; rulings. Simpan ringkasan ke memori Obsidian (mis. `Countimo/Reviews/2026-12-15-full-phase2-review.md`). Boleh bertahap dan minta "lanjut" bila konteks mulai panjang.

**Environment:**
```bash
cd "/home/cyclone/.local/share/opencode/worktree/f76042/fase-2-gap-closure"
export DATABASE_URL="postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev"
export COUNTIMO_PG_DUMP_BIN=/nonexistent/pg_dump COUNTIMO_PG_RESTORE_BIN=/nonexistent/pg_restore
```
Catatan: `s1a_3_backup_manager_real_sha256_verification` flaky karena environment (buktikan pre-existing); jangan pakai `pg_dump`/`pg_restore` host v17.

Tutup laporan dengan menyebut bahwa tidak ada sub-agent yang digunakan.
