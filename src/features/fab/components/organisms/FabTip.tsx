import { useQueryClient, useSuspenseQuery } from "@tanstack/react-query";
import { useEffect } from "react";

import { useTheme } from "@/features/settings";
import { HintBubble } from "@/shared/ui/molecules";

import { onFabTipShown } from "../../api/fabApi";
import { fabKeys, fabQueries } from "../../queries/fabQueries";

/**
 * Content of the hint window shown beside the floating button. The window
 * ignores the mouse, so this is display only. The settings are re-read each
 * time it is shown because the user may have changed them since.
 */
export function FabTip() {
  useTheme();
  const queryClient = useQueryClient();
  const { data: settings } = useSuspenseQuery(fabQueries.settings());

  useEffect(() => {
    const unlisten = onFabTipShown(() => {
      void queryClient.invalidateQueries({ queryKey: fabKeys.settings() });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient]);

  return (
    <div className="flex h-screen w-screen items-center">
      <HintBubble
        className="w-full"
        title={settings.actions.length === 0 ? "New note" : "Quick actions"}
        description="Right-click to hide it for a minute"
      />
    </div>
  );
}
