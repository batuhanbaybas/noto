import { z } from "zod";

/** Error shape returned by structured Rust commands. */
const commandErrorSchema = z.object({ kind: z.string(), message: z.string() });

/** Turns whatever a rejected `invoke` produced into a readable Error. */
export function toCommandError(reason: unknown): Error {
  const parsed = commandErrorSchema.safeParse(reason);
  if (parsed.success) {
    return new Error(`${parsed.data.kind}: ${parsed.data.message}`);
  }
  return reason instanceof Error ? reason : new Error(String(reason));
}
