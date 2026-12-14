import { DEFAULT_THEME, themeSchema, type Theme } from "../schemas/themeSchema";

/**
 * The theme is a per-device look preference, not note data, so it lives in the
 * webview's localStorage (shared by all windows of the app) rather than SQLite.
 */
export const THEME_STORAGE_KEY = "noto.theme";

export function readTheme(): Theme {
  try {
    const parsed = themeSchema.safeParse(
      localStorage.getItem(THEME_STORAGE_KEY),
    );
    return parsed.success ? parsed.data : DEFAULT_THEME;
  } catch {
    return DEFAULT_THEME;
  }
}

export function writeTheme(theme: Theme): void {
  try {
    localStorage.setItem(THEME_STORAGE_KEY, theme);
  } catch {
    // Storage unavailable: the choice still applies until the window closes.
  }
}
