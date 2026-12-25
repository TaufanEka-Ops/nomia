const ROMAN_MONTHS = [
  "",
  "I",
  "II",
  "III",
  "IV",
  "V",
  "VI",
  "VII",
  "VIII",
  "IX",
  "X",
  "XI",
  "XII",
];

/** Local real-time preview that mirrors the server token engine. */
export function previewNumberingPattern(
  pattern: string,
  counter = 1,
  now: Date = new Date(),
): string {
  const yyyy = String(now.getFullYear());
  const yy = yyyy.slice(-2);
  const month = now.getMonth() + 1;
  const mm = String(month).padStart(2, "0");
  const dd = String(now.getDate()).padStart(2, "0");
  let hasCounter = false;
  let out = pattern.replace(/\{([^{}]+)\}/g, (_full, rawKey: string) => {
    const key = rawKey.trim();
    if (/^#+$/.test(key)) {
      hasCounter = true;
      return String(counter).padStart(key.length, "0");
    }
    switch (key) {
      case "YYYY":
        return yyyy;
      case "YY":
        return yy;
      case "MM":
        return mm;
      case "DD":
        return dd;
      case "ROMAN_MM":
        return ROMAN_MONTHS[month] ?? "";
      default:
        return `{${rawKey}}`;
    }
  });
  if (!pattern.includes("{")) {
    out = pattern
      .replace(/YYYY/g, yyyy)
      .replace(/YY/g, yy)
      .replace(/MM/g, mm)
      .replace(/DD/g, dd)
      .replace(/#+/g, (hashes) => {
        hasCounter = true;
        return String(counter).padStart(hashes.length, "0");
      });
  }
  if (!hasCounter) out += String(counter).padStart(5, "0");
  return out;
}
