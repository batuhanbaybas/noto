import { cn } from "@/shared/lib/utils";

/**
 * The noto "folded n" mark, drawn in the current text colour. Same geometry as
 * the sources in `src-tauri/icons/source`. Decorative: put the name next to it
 * when it has to be read out.
 */
export function Logo({ className }: { className?: string }) {
  return (
    <svg
      viewBox="2 2 20 20"
      fill="currentColor"
      aria-hidden="true"
      className={cn("size-4 shrink-0", className)}
    >
      <path d="M4 21V11a8 8 0 0 1 16 0v4h-4.5a1 1 0 0 0-1 1v-5a2.5 2.5 0 0 0-5 0v10z" />
      <path d="M15.2 16.2H20L15.2 21z" />
    </svg>
  );
}
