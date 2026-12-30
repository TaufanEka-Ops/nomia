import React, { createContext, useContext, useEffect, useMemo, useState } from "react";
import { MotionConfig } from "framer-motion";

export type BotanicalTheme = "light" | "dark";
export type UiDensity = "comfortable" | "compact";

interface ThemeContextValue {
  theme: BotanicalTheme;
  setTheme: (theme: BotanicalTheme) => void;
  toggleTheme: () => void;
  density: UiDensity;
  setDensity: (density: UiDensity) => void;
  reduceMotion: boolean;
  setReduceMotion: (reduce: boolean) => void;
  beginnerGuideMode: boolean;
  setBeginnerGuideMode: (enabled: boolean) => void;
}

const ThemeContext = createContext<ThemeContextValue | null>(null);

const PREFS_KEY = "nomia_ui_prefs_v1";

function loadSavedPrefs(): Partial<{
  theme: BotanicalTheme;
  density: UiDensity;
  reduceMotion: boolean;
  beginnerGuideMode: boolean;
}> {
  if (typeof window === "undefined" || !window.localStorage) return {};
  try {
    const raw = window.localStorage.getItem(PREFS_KEY);
    return raw ? JSON.parse(raw) : {};
  } catch {
    return {};
  }
}

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const [theme, setTheme] = useState<BotanicalTheme>(() => {
    const saved = loadSavedPrefs().theme;
    return saved === "dark" || saved === "light" ? saved : "light";
  });
  const [density, setDensity] = useState<UiDensity>(() => {
    const saved = loadSavedPrefs().density;
    return saved === "compact" || saved === "comfortable" ? saved : "comfortable";
  });
  const [reduceMotion, setReduceMotion] = useState<boolean>(() => {
    const saved = loadSavedPrefs().reduceMotion;
    if (typeof saved === "boolean") return saved;
    if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
      return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    }
    return false;
  });
  const [beginnerGuideMode, setBeginnerGuideMode] = useState<boolean>(() => {
    const saved = loadSavedPrefs().beginnerGuideMode;
    return typeof saved === "boolean" ? saved : true;
  });

  useEffect(() => {
    const root = document.documentElement;
    root.setAttribute("data-theme", theme);
    root.classList.toggle("dark", theme === "dark");
    root.setAttribute("data-density", density);
    root.setAttribute("data-reduce-motion", reduceMotion ? "true" : "false");
    try {
      window.localStorage?.setItem(
        PREFS_KEY,
        JSON.stringify({ theme, density, reduceMotion, beginnerGuideMode }),
      );
    } catch {
      // Ignore storage quota / private mode errors
    }
  }, [theme, density, reduceMotion, beginnerGuideMode]);

  const value = useMemo<ThemeContextValue>(
    () => ({
      theme,
      setTheme,
      toggleTheme: () => setTheme((prev) => (prev === "light" ? "dark" : "light")),
      density,
      setDensity,
      reduceMotion,
      setReduceMotion,
      beginnerGuideMode,
      setBeginnerGuideMode,
    }),
    [theme, density, reduceMotion, beginnerGuideMode],
  );

  return (
    <ThemeContext.Provider value={value}>
      <MotionConfig reducedMotion={reduceMotion ? "always" : "user"}>
        {children}
      </MotionConfig>
    </ThemeContext.Provider>
  );
}

export function useTheme(): ThemeContextValue {
  const ctx = useContext(ThemeContext);
  if (!ctx) {
    throw new Error("useTheme harus dipanggil di dalam ThemeProvider");
  }
  return ctx;
}
