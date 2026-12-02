import glossaryData from "../generated/glossary.json";
import manifestData from "../generated/manifest.json";
import type { GlossaryTerm, UiDoctypeSchema, UiManifestEntry } from "./types";

const schemaModules = import.meta.glob("../generated/schemas/*.json", {
  eager: true,
}) as Record<string, { default?: UiDoctypeSchema } | UiDoctypeSchema>;

const schemaMap = new Map<string, UiDoctypeSchema>();
for (const [path, mod] of Object.entries(schemaModules)) {
  const schema = ("default" in mod && mod.default ? mod.default : mod) as UiDoctypeSchema;
  const fallbackSlug = path.split("/").pop()?.replace(/\.json$/, "") ?? "";
  schemaMap.set(schema.slug || fallbackSlug, schema);
}

export const MANIFEST: UiManifestEntry[] = manifestData as UiManifestEntry[];

export const GLOSSARY: GlossaryTerm[] = (
  glossaryData as { terms: GlossaryTerm[] }
).terms;

const glossaryByKey = new Map<string, GlossaryTerm>(
  GLOSSARY.map((term) => [term.glossary_key, term]),
);

export function getSchema(slug: string): UiDoctypeSchema | undefined {
  return schemaMap.get(slug);
}

export function getGlossaryTerm(key: string | null | undefined): GlossaryTerm | undefined {
  if (!key) return undefined;
  return glossaryByKey.get(key);
}
