import { useState, type ReactNode } from "react";
import { useSuspenseQuery } from "@tanstack/react-query";
import { Trash2, X } from "lucide-react";

import { cn } from "@/shared/lib/utils";
import { Button, Logo } from "@/shared/ui/atoms";

import { tutorialSteps, type StepId } from "../../lib/steps";
import { useFinishTutorial } from "../../queries/onboardingMutations";
import { onboardingQueries } from "../../queries/onboardingQueries";
import type { Platform } from "../../schemas/platformSchema";
import { FabIllustration } from "./FabIllustration";
import { RestoreIllustration } from "./RestoreIllustration";
import { TrayIllustration } from "./TrayIllustration";

interface TutorialProps {
  /**
   * Renders the sample note. The page supplies it, because the note frame is a
   * template and an organism must not import one.
   */
  renderNote: (highlightDismiss: boolean) => ReactNode;
}

function illustration(
  id: StepId,
  platform: Platform,
  renderNote: TutorialProps["renderNote"],
): ReactNode {
  switch (id) {
    case "tray":
      return <TrayIllustration platform={platform} />;
    case "create":
      return <FabIllustration />;
    case "write":
      return renderNote(false);
    case "dismiss":
      return (
        <div className="flex flex-col items-center gap-3">
          {renderNote(true)}
          <div className="flex gap-2 text-xs text-foreground">
            <span className="flex items-center gap-1.5 rounded-lg bg-background px-2.5 py-1.5">
              <X className="size-4" /> Hides it
            </span>
            <span className="flex items-center gap-1.5 rounded-lg bg-background px-2.5 py-1.5">
              <Trash2 className="size-4" /> Deletes it
            </span>
          </div>
        </div>
      );
    case "restore":
      return <RestoreIllustration />;
  }
}

/** Short walkthrough of how noto is used, shown on first launch. */
export function Tutorial({ renderNote }: TutorialProps) {
  const { data: platform } = useSuspenseQuery(onboardingQueries.platform());
  const finish = useFinishTutorial();
  const [index, setIndex] = useState(0);
  const steps = tutorialSteps(platform);
  const step = steps[index];
  if (!step) return null;
  const last = index === steps.length - 1;

  return (
    <div className="flex h-screen w-screen cursor-default flex-col bg-background px-5 pt-3 pb-5 text-foreground select-none">
      <header className="flex h-9 shrink-0 items-center justify-between">
        <span className="flex items-center gap-1.5 text-sm font-semibold">
          <Logo className="size-[18px]" /> noto
        </span>
        <Button
          variant="ghost"
          size="sm"
          disabled={finish.isPending}
          onClick={() => finish.mutate(false)}
        >
          {last ? "Close" : "Skip"}
        </Button>
      </header>
      <div
        aria-hidden
        className="mt-2 flex h-72 shrink-0 items-center justify-center overflow-hidden rounded-2xl bg-note-yellow/45 dark:bg-note-yellow/15"
      >
        {illustration(step.id, platform, renderNote)}
      </div>
      <div aria-live="polite" className="min-h-0 flex-1 px-2 pt-6 text-center">
        <h1 className="text-lg font-semibold">{step.title}</h1>
        <p className="mt-2 text-sm leading-relaxed text-muted-foreground">
          {step.description}
        </p>
      </div>
      {finish.error ? (
        <p role="alert" className="pb-3 text-center text-xs text-destructive">
          {finish.error.message}
        </p>
      ) : null}
      <div aria-hidden className="flex justify-center gap-1.5 pb-4">
        {steps.map((entry, position) => (
          <span
            key={entry.id}
            className={cn(
              "h-1.5 rounded-full transition-all",
              position === index ? "w-5 bg-foreground" : "w-1.5 bg-foreground/25",
            )}
          />
        ))}
      </div>
      <div className="flex gap-2">
        {index > 0 ? (
          <Button
            variant="outline"
            size="lg"
            className="w-24"
            disabled={finish.isPending}
            onClick={() => setIndex(index - 1)}
          >
            Back
          </Button>
        ) : null}
        <Button
          size="lg"
          className="flex-1"
          disabled={finish.isPending}
          onClick={() => (last ? finish.mutate(true) : setIndex(index + 1))}
        >
          {last ? "Create my first note" : "Next"}
        </Button>
      </div>
    </div>
  );
}
