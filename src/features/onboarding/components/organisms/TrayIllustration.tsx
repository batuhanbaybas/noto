import {
  ArrowDown,
  ArrowUp,
  BatteryMedium,
  ChevronUp,
  Volume2,
  Wifi,
} from "lucide-react";

import { Logo } from "@/shared/ui/atoms";

import type { Platform } from "../../schemas/platformSchema";

const LOCATION: Record<Platform, string> = {
  macos: "Top right of your screen",
  windows: "Bottom right, next to the clock",
  linux: "Usually top right",
};

/** Where to find the noto icon on this operating system. */
export function TrayIllustration({ platform }: { platform: Platform }) {
  const below = platform === "windows";
  const Arrow = below ? ArrowDown : ArrowUp;
  return (
    <div
      className={`flex items-center gap-4 ${below ? "flex-col-reverse" : "flex-col"}`}
    >
      <div className="flex w-72 items-center justify-end gap-3 rounded-xl bg-background px-3 py-1.5 text-foreground [&>svg]:size-4">
        {below ? <ChevronUp /> : null}
        <span className="rounded-lg bg-note-yellow p-1 text-note-ink ring-3 ring-note-ink">
          <Logo />
        </span>
        <Wifi />
        {platform === "macos" ? <BatteryMedium /> : <Volume2 />}
        {platform !== "linux" ? <span className="text-xs">14:32</span> : null}
      </div>
      <p className="flex items-center gap-1.5 text-xs">
        <Arrow className="size-4" />
        {LOCATION[platform]}
      </p>
    </div>
  );
}
