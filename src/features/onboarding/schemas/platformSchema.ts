import { z } from "zod";

export const platformSchema = z.enum(["macos", "windows", "linux"]);

export type Platform = z.infer<typeof platformSchema>;
