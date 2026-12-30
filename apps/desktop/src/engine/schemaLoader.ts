import glossaryData from "../generated/glossary.json";
import manifestData from "../generated/manifest.json";
import { apiClient, type MetaSchemaFetchResult } from "./apiClient";
import type { GlossaryTerm, UiDoctypeSchema, UiManifestEntry } from "./types";

export const SCHEMA_CACHE_MAX_ENTRIES = 64;

interface CachedSchemaEntry {
  schema: UiDoctypeSchema;
  etag?: string;
}

export type SchemaFetcher = (slug: string, etag?: string) => Promise<MetaSchemaFetchResult>;

/**
 * Bounded 64-entry LRU cache + ETag-aware server-driven lazy schema loader.
 * Replaces Phase 0 eager Vite `import.meta.glob` bundling of all DocTypes.
 */
export class LruSchemaCache {
  private readonly maxEntries: number;
  private readonly cache = new Map<string, CachedSchemaEntry>();
  private readonly inflight = new Map<string, Promise<UiDoctypeSchema>>();

  constructor(maxEntries = SCHEMA_CACHE_MAX_ENTRIES) {
    this.maxEntries = maxEntries;
  }

  get size(): number {
    return this.cache.size;
  }

  has(slug: string): boolean {
    return this.cache.has(slug);
  }

  keys(): string[] {
    return Array.from(this.cache.keys());
  }

  get(slug: string): CachedSchemaEntry | undefined {
    const entry = this.cache.get(slug);
    if (!entry) return undefined;
    // Refresh LRU recency
    this.cache.delete(slug);
    this.cache.set(slug, entry);
    return entry;
  }

  set(slug: string, schema: UiDoctypeSchema, etag?: string): void {
    if (this.cache.has(slug)) {
      this.cache.delete(slug);
    } else if (this.cache.size >= this.maxEntries) {
      const oldestKey = this.cache.keys().next().value;
      if (oldestKey !== undefined) {
        this.cache.delete(oldestKey);
      }
    }
    this.cache.set(slug, { schema, etag });
  }

  clear(): void {
    this.cache.clear();
  }

  async load(
    slug: string,
    fetcher: SchemaFetcher = (s, etag) => apiClient.getMetaDoctype(s, etag),
  ): Promise<UiDoctypeSchema> {
    const existing = this.inflight.get(slug);
    if (existing) return existing;

    const cached = this.cache.get(slug);
    const promise = fetcher(slug, cached?.etag)
      .then((result) => {
        if (result.status === 304) {
          if (!cached) {
            throw new Error(`Server mengembalikan 304 untuk '${slug}' tanpa entri cache lokal`);
          }
          this.get(slug);
          return cached.schema;
        }
        this.set(slug, result.schema, result.etag);
        return result.schema;
      })
      .finally(() => {
        this.inflight.delete(slug);
      });
    this.inflight.set(slug, promise);
    return promise;
  }
}

export const schemaCache = new LruSchemaCache(SCHEMA_CACHE_MAX_ENTRIES);

export const MANIFEST: UiManifestEntry[] = manifestData as UiManifestEntry[];

export const GLOSSARY: GlossaryTerm[] = (
  glossaryData as { terms: GlossaryTerm[] }
).terms;

const glossaryByKey = new Map<string, GlossaryTerm>(
  GLOSSARY.map((term) => [term.glossary_key, term]),
);

export function getSchema(slug: string): UiDoctypeSchema | undefined {
  return schemaCache.get(slug)?.schema;
}

export function fetchSchema(
  slug: string,
  fetcher?: SchemaFetcher,
): Promise<UiDoctypeSchema> {
  return schemaCache.load(slug, fetcher);
}

export function registerSchemaFixture(schema: UiDoctypeSchema, etag?: string): void {
  schemaCache.set(schema.slug, schema, etag);
}

export function clearSchemaCache(): void {
  schemaCache.clear();
}

export function getGlossaryTerm(key: string | null | undefined): GlossaryTerm | undefined {
  if (!key) return undefined;
  return glossaryByKey.get(key);
}
