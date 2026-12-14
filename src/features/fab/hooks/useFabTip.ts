import { useCallback, useEffect, useRef } from "react";

import { hideFabTip, showFabTip } from "../api/fabApi";
import { TIP_DELAY_MS } from "../lib/fabLayout";

/**
 * The hover hint. It appears after the pointer rests on the button and goes
 * away when the pointer leaves or the fan opens (`blocked`).
 */
export function useFabTip(blocked: boolean) {
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const shown = useRef(false);
  const blockedNow = useRef(blocked);
  blockedNow.current = blocked;

  const hideTip = useCallback(() => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    if (!shown.current) return;
    shown.current = false;
    void hideFabTip().catch(() => undefined);
  }, []);

  const showTip = useCallback(() => {
    if (blockedNow.current || timer.current) return;
    timer.current = setTimeout(() => {
      timer.current = null;
      shown.current = true;
      // The hint is optional: if it cannot be shown, nothing is lost.
      void showFabTip().catch(() => {
        shown.current = false;
      });
    }, TIP_DELAY_MS);
  }, []);

  useEffect(() => {
    if (blocked) hideTip();
  }, [blocked, hideTip]);

  useEffect(() => hideTip, [hideTip]);

  return { showTip, hideTip };
}
