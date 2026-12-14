import {
  Eye,
  FilePlus,
  Keyboard,
  List,
  Trash2,
  type LucideIcon,
} from "lucide-react";

import type { QuickAction } from "../schemas/fabSchema";

export interface QuickActionInfo {
  action: QuickAction;
  label: string;
  Icon: LucideIcon;
}

/** Every action the fan can offer, in the default order. */
export const QUICK_ACTIONS: readonly QuickActionInfo[] = [
  { action: "new_note", label: "New note", Icon: FilePlus },
  { action: "all_notes", label: "All notes", Icon: List },
  { action: "toggle_notes", label: "Show / hide notes", Icon: Eye },
  { action: "recently_deleted", label: "Recently deleted", Icon: Trash2 },
  { action: "shortcuts", label: "Keyboard shortcuts", Icon: Keyboard },
];

export function quickActionInfo(action: QuickAction): QuickActionInfo {
  const info = QUICK_ACTIONS.find((entry) => entry.action === action);
  if (!info) throw new Error(`Unknown quick action: ${action}`);
  return info;
}
