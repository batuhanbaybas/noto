import { ListWindowLayout } from "@/shared/ui/templates";

import { FabSettingsSection } from "./FabSettingsSection";
import { ThemeToggle } from "./ThemeToggle";

/** The Settings window. */
export function SettingsWindow() {
  return (
    <ListWindowLayout
      title="Settings"
      current="settings"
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
      </div>
    </ListWindowLayout>
  );
}
