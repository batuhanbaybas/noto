import { z } from "zod";

const axisSchema = z.union([z.literal(1), z.literal(-1)]);

/** Which way the fan opens, as decided by the backend from the screen position. */
export const directionSchema = z.object({ dx: axisSchema, dy: axisSchema });

export type Direction = z.infer<typeof directionSchema>;

export const quickActionSchema = z.enum([
  "new_note",
  "all_notes",
  "toggle_notes",
  "recently_deleted",
  "shortcuts",
]);

export type QuickAction = z.infer<typeof quickActionSchema>;
