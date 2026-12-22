import { useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import {
  createFileRoute,
  Outlet,
  useNavigate,
  useRouterState,
} from "@tanstack/react-router";
import { List, Settings, Trash2 } from "lucide-react";

import { appQueries } from "@/features/settings";
import { appPageSchema, type AppPage } from "@/shared/lib/appPages";
import { onNavigateRequest } from "@/shared/lib/windowApi";
import { AppSidebar, type SidebarEntry } from "@/shared/ui/organisms";
import { AppShellLayout } from "@/shared/ui/templates";

const ENTRIES: readonly SidebarEntry<AppPage>[] = [
  { value: "notes", label: "All Notes", icon: <List /> },
  { value: "trash", label: "Recently Deleted", icon: <Trash2 /> },
  { value: "settings", label: "Settings", icon: <Settings /> },
];

export const Route = createFileRoute("/_app")({ component: AppShell });

function AppShell() {
  const navigate = useNavigate();
  const segment = useRouterState({
    select: (state) => state.location.pathname.split("/")[1],
  });
  const parsed = appPageSchema.safeParse(segment);
  const current = parsed.success ? parsed.data : null;
  const { data: version } = useQuery(appQueries.version());

  const goTo = (page: AppPage) => void navigate({ to: `/${page}` });

  // Rust asks for a page when the tray menu or the floating button is used
  // while this window is already open.
  useEffect(() => {
    const unlisten = onNavigateRequest((page) => {
      void navigate({ to: `/${page}` });
    });
    return () => void unlisten.then((stop) => stop());
  }, [navigate]);

  return (
    <AppShellLayout
      pageKey={current ?? "none"}
      sidebar={
        <AppSidebar
          entries={ENTRIES}
          current={current}
          onSelect={goTo}
          footer={version ? `Version ${version}` : undefined}
        />
      }
    >
      <Outlet />
    </AppShellLayout>
  );
}
