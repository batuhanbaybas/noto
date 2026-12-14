const DAY_MS = 24 * 60 * 60 * 1000;
const HOUR_MS = 60 * 60 * 1000;
const MINUTE_MS = 60 * 1000;

const formatter = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });

/** "2 days ago", "yesterday", "5 minutes ago", ... for a past timestamp. */
export function timeAgo(timestamp: number, now = Date.now()): string {
  const elapsed = Math.max(0, now - timestamp);
  if (elapsed >= DAY_MS)
    return formatter.format(-Math.floor(elapsed / DAY_MS), "day");
  if (elapsed >= HOUR_MS)
    return formatter.format(-Math.floor(elapsed / HOUR_MS), "hour");
  if (elapsed >= MINUTE_MS)
    return formatter.format(-Math.floor(elapsed / MINUTE_MS), "minute");
  return "just now";
}

/** Whole days until a future timestamp, never below zero. */
export function daysUntil(timestamp: number, now = Date.now()): number {
  return Math.max(0, Math.ceil((timestamp - now) / DAY_MS));
}
