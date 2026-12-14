import { z } from "zod";

import { NOTE_COLORS } from "@/shared/lib/noteColors";

const axisSchema = z.union([z.literal(1), z.literal(-1)]);

/** Which way the fan opens, as decided by the backend from the screen position. */
export const directionSchema = z.object({ dx: axisSchema, dy: axisSchema });

export type Direction = z.infer<typeof directionSchema>;

export const quickActionSchema = z.enum([
  "new_note",
  "all_notes",
  "toggle_notes",
  "recently_deleted",
]);

export type QuickAction = z.infer<typeof quickActionSchema>;

export const cornerSchema = z.enum([
  "top_left",
  "top_right",
  "bottom_left",
  "bottom_right",
]);

export type Corner = z.infer<typeof cornerSchema>;

/** Opacity limits in percent. Keep in sync with `fab/settings.rs`. */
export const MIN_OPACITY = 10;
export const MAX_OPACITY = 100;

const opacitySchema = z.number().int().min(MIN_OPACITY).max(MAX_OPACITY);

/** What the user chose for the button; mirrors `FabSettings` in Rust. */
export const fabSettingsSchema = z.object({
  corner: cornerSchema,
  /** A note color key, or `null` to follow the app theme. */
  color: z.enum(NOTE_COLORS).nullable(),
  idleOpacity: opacitySchema,
  hoverOpacity: opacitySchema,
  /** Items of the fan, in display order. Empty: a click makes a new note. */
  actions: z.array(quickActionSchema),
});

export type FabSettings = z.infer<typeof fabSettingsSchema>;

/** Whether the button is on, and whether it is tucked away for a moment. */
export const fabStatusSchema = z.object({
  enabled: z.boolean(),
  hidden: z.boolean(),
});
export type FabStatus = z.infer<typeof fabStatusSchema>;
