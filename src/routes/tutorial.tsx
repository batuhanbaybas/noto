import { createFileRoute } from "@tanstack/react-router";
import { Pin, Trash2, X } from "lucide-react";

import { Tutorial, onboardingQueries } from "@/features/onboarding";
import { useTheme } from "@/features/settings";
import { cn } from "@/shared/lib/utils";
import { ColorPicker } from "@/shared/ui/molecules";
import { NoteWindowFrame } from "@/shared/ui/templates";

export const Route = createFileRoute("/tutorial")({
  loader: ({ context }) =>
    context.queryClient.ensureQueryData(onboardingQueries.platform()),
  component: TutorialPage,
});

const HIGHLIGHT = "rounded-md bg-background text-foreground ring-2 ring-current";

/** The real note frame with sample text, shrunk to fit the illustration. */
function sampleNote(highlightDismiss: boolean) {
  const mark = cn("p-1", highlightDismiss && HIGHLIGHT);
  return (
    <div inert className="h-[9.25rem] w-[22rem]">
      <NoteWindowFrame
        color="yellow"
        toolbarVisible
        className="h-[11.56rem] w-[27.5rem] origin-top-left scale-80"
        toolbarStart={<ColorPicker value="yellow" onChange={() => {}} />}
        toolbarEnd={
          <div className="flex items-center gap-0.5 [&_svg]:size-4">
            <span className="p-1">
              <Pin />
            </span>
            <span className={mark}>
              <Trash2 />
            </span>
            <span className={mark}>
              <X />
            </span>
          </div>
        }
      >
        <p className="text-sm">Call the dentist</p>
      </NoteWindowFrame>
    </div>
  );
}

function TutorialPage() {
  useTheme();
  return <Tutorial renderNote={sampleNote} />;
}
