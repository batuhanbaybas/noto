import { useOpenTutorial } from "@/features/onboarding";
import { Button } from "@/shared/ui/atoms";
import { ListWindowLayout } from "@/shared/ui/templates";

import { FabSettingsSection } from "./FabSettingsSection";
import { ThemeToggle } from "./ThemeToggle";

/** The Settings window. */
export function SettingsWindow() {
  const tutorial = useOpenTutorial();
  return (
    <ListWindowLayout
      title="Settings"
      headerActions={<ThemeToggle />}
      footer={
        <p className="shrink-0 border-t px-4 py-2 text-xs text-muted-foreground">
          The floating button settings are saved on this device and apply
          immediately.
        </p>
      }
    >
      <div className="pb-10">
        <FabSettingsSection />
        <section className="space-y-3 border-t px-4 py-4">
          <h2 className="text-sm font-semibold">Help</h2>
          <Button
            size="xs"
            variant="outline"
            disabled={tutorial.isPending}
            onClick={() => tutorial.mutate()}
          >
            Show tutorial
          </Button>
          {tutorial.error ? (
            <p role="alert" className="text-xs text-destructive">
              {tutorial.error.message}
            </p>
          ) : null}
        </section>
      </div>
    </ListWindowLayout>
  );
}
