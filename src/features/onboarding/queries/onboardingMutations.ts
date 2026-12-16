import { useMutation } from "@tanstack/react-query";

import { finishTutorial, openTutorial } from "../api/onboardingApi";

export function useOpenTutorial() {
  return useMutation({ mutationFn: openTutorial });
}

export function useFinishTutorial() {
  return useMutation({ mutationFn: finishTutorial });
}
