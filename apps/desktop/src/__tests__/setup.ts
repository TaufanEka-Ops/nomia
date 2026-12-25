import "@testing-library/jest-dom/vitest";

// jsdom does not implement PointerEvent; fall back to MouseEvent so pointer tests carry clientX/clientY.
if (typeof window !== "undefined" && !("PointerEvent" in window)) {
  (window as unknown as { PointerEvent: typeof MouseEvent }).PointerEvent = MouseEvent;
}

// Some Node/jsdom combinations expose no usable localStorage. Provide a tiny in-memory
// Storage-compatible shim for tests that assert panel-width / session persistence.
if (typeof window !== "undefined" && !window.localStorage) {
  const store = new Map<string, string>();
  const shim: Storage = {
    get length() {
      return store.size;
    },
    clear: () => store.clear(),
    getItem: (key: string) => (store.has(key) ? store.get(key)! : null),
    key: (index: number) => Array.from(store.keys())[index] ?? null,
    removeItem: (key: string) => {
      store.delete(key);
    },
    setItem: (key: string, value: string) => {
      store.set(key, String(value));
    },
  };
  Object.defineProperty(window, "localStorage", { configurable: true, value: shim });
  Object.defineProperty(globalThis, "localStorage", { configurable: true, value: shim });
}
