import { z } from "zod";

/** The pages of the main window. Mirrors `Page` in Rust (windows/app_window.rs). */
export const appPageSchema = z.enum(["notes", "trash", "settings"]);
export type AppPage = z.infer<typeof appPageSchema>;
