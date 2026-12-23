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

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const [theme, setTheme] = useState<BotanicalTheme>("light");
  const [density, setDensity] = useState<UiDensity>("comfortable");
  const [reduceMotion, setReduceMotion] = useState<boolean>(() => {
    if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
      return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    }
    return false;
  });
  const [beginnerGuideMode, setBeginnerGuideMode] = useState<boolean>(true);

  useEffect(() => {
    const root = document.documentElement;
    root.setAttribute("data-theme", theme);
    root.classList.toggle("dark", theme === "dark");
    root.setAttribute("data-density", density);
    root.setAttribute("data-reduce-motion", reduceMotion ? "true" : "false");
  }, [theme, density, reduceMotion]);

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
