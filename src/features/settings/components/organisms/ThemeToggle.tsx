import { Monitor, Moon, Sun } from "lucide-react";

import { SegmentedControl, type SegmentedOption } from "@/shared/ui/molecules";

import { useTheme } from "../../hooks/useTheme";
import type { Theme } from "../../schemas/themeSchema";

const OPTIONS: readonly SegmentedOption<Theme>[] = [
  { value: "light", label: "Light", icon: <Sun /> },
  { value: "system", label: "Match system", icon: <Monitor /> },
  { value: "dark", label: "Dark", icon: <Moon /> },
];

/** Light / system / dark switch for the app's regular windows. */
export function ThemeToggle() {
  const { theme, setTheme } = useTheme();

  return (
    <SegmentedControl
      label="Theme"
      value={theme}
      options={OPTIONS}
      onChange={setTheme}
    />
  );
}
