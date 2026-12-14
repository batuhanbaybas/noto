import { z } from "zod";

export const bindingSchema = z.object({
  action: z.string(),
  label: z.string(),
  description: z.string(),
  /** Null when the user turned the shortcut off. */
  accelerator: z.string().nullable(),
  defaultAccelerator: z.string(),
  isDefault: z.boolean(),
  /** False if the shortcut is set but the OS or another app refused it. */
  active: z.boolean(),
});

export type Binding = z.infer<typeof bindingSchema>;

export const bindingsSchema = z.array(bindingSchema);
