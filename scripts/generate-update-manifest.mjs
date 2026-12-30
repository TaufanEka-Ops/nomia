#!/usr/bin/env node
// Mengumpulkan artefak updater bertanda tangan + membuat latest.json (format statis Tauri updater).
// Penggunaan:
//   node scripts/generate-update-manifest.mjs --base-url https://updates.countimo.id
//   (opsional) --version 0.1.0 --notes "Perbaikan ..." --out dist/updates/latest.json
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
function argValue(name, fallback) {
  const index = args.indexOf(name);
  return index >= 0 && args[index + 1] ? args[index + 1] : fallback;
}

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const tauriConf = JSON.parse(
  fs.readFileSync(path.join(root, "apps/desktop/src-tauri/tauri.conf.json"), "utf8"),
);
const version = argValue("--version", tauriConf.version);
const baseUrl = argValue("--base-url", "https://updates.countimo.id").replace(/\/+$/, "");
const notes = argValue("--notes", `Pembaruan Nomia ${version}`);
const outDir = path.resolve(root, argValue("--out", "dist/updates/latest.json"));
const collectDir = path.dirname(outDir);
fs.mkdirSync(collectDir, { recursive: true });

const platforms = {};
const copied = new Set();

function listFiles(dir) {
  try {
    return fs
      .readdirSync(dir)
      .filter((name) => fs.statSync(path.join(dir, name)).isFile());
  } catch {
    return [];
  }
}

function register(key, dir, file) {
  if (platforms[key]) return true;
  const sigPath = path.join(dir, `${file}.sig`);
  if (!fs.existsSync(sigPath)) return false;
  const signature = fs.readFileSync(sigPath, "utf8").trim();
  if (!signature) return false;
  platforms[key] = {
    signature,
    url: `${baseUrl}/${encodeURIComponent(file)}`,
  };
  for (const name of [file, `${file}.sig`]) {
    const src = path.join(dir, name);
    const dst = path.join(collectDir, name);
    if (fs.existsSync(src) && !copied.has(dst)) {
      fs.copyFileSync(src, dst);
      copied.add(dst);
    }
  }
  return true;
}

const productPrefix = (tauriConf.productName || "Nomia").toLowerCase();
const matchesProduct = (file) => file.toLowerCase().startsWith(productPrefix);

const linuxDir = path.join(root, "dist/linux");
for (const file of listFiles(linuxDir)) {
  if (!matchesProduct(file)) continue;
  if (file.endsWith(".AppImage.tar.gz")) {
    register("linux-x86_64-appimage", linuxDir, file);
  } else if (file.endsWith(".deb")) {
    register("linux-x86_64-deb", linuxDir, file);
  } else if (file.endsWith(".AppImage")) {
    register("linux-x86_64-appimage", linuxDir, file);
  }
}

const windowsDir = path.join(root, "dist/windows");
for (const file of listFiles(windowsDir)) {
  if (!matchesProduct(file)) continue;
  if (file.endsWith("-setup.exe") || file.endsWith("-setup.exe.zip") || file.endsWith(".nsis.zip")) {
    register("windows-x86_64-nsis", windowsDir, file);
  } else if (file.endsWith(".msi") || file.endsWith(".msi.zip")) {
    register("windows-x86_64-msi", windowsDir, file);
  }
}

const macosDir = path.join(root, "dist/macos");
for (const file of listFiles(macosDir)) {
  if (!file.endsWith(".app.tar.gz")) continue;
  const sigPath = path.join(macosDir, `${file}.sig`);
  if (!fs.existsSync(sigPath)) continue;
  const signature = fs.readFileSync(sigPath, "utf8").trim();
  if (!signature) continue;
  const url = `${baseUrl}/${encodeURIComponent(file)}`;
  for (const arch of ["aarch64", "x86_64"]) {
    platforms[`darwin-${arch}`] = { signature, url };
  }
  for (const name of [file, `${file}.sig`]) {
    const src = path.join(macosDir, name);
    const dst = path.join(collectDir, name);
    if (fs.existsSync(src) && !copied.has(dst)) {
      fs.copyFileSync(src, dst);
      copied.add(dst);
    }
  }
}

if (Object.keys(platforms).length === 0) {
  console.error(
    "Tidak ada artefak updater bertanda tangan (.sig) yang ditemukan di dist/linux, dist/windows, atau dist/macos.",
  );
  console.error(
    "Bangun minimal satu platform dengan skrip build (TAURI_SIGNING_PRIVATE_KEY / .secrets/countimo-updater.key) terlebih dahulu.",
  );
  process.exit(1);
}

const manifest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  platforms,
};
fs.writeFileSync(outDir, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");
console.log(`==> Manifest updater dibuat: ${outDir}`);
for (const key of Object.keys(platforms)) {
  console.log(`    ${key}: ${platforms[key].url}`);
}
