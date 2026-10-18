import {
  CommandDispatcher,
  DEFAULT_PROFILE,
  PERMISSION_IDS,
  shortcutFromEvent,
  type CommandContext,
  type CommandId,
  type InvocationSource,
} from "@pattern-cad/command-registry";
import { useCallback, useEffect, useMemo, useState } from "react";
import { LoginPage } from "./pages/LoginPage.tsx";
import { ProjectPage } from "./pages/ProjectPage.tsx";
import { ProjectsPage } from "./pages/ProjectsPage.tsx";
import { TenantPage } from "./pages/TenantPage.tsx";
import { parseRoute, routePath, type Route } from "./routes.ts";
import type { Services, TenantSummary } from "./services.ts";
import { CommandPalette } from "./shell/CommandPalette.tsx";
import { StatusBar } from "./shell/StatusBar.tsx";
import { EmptyState } from "./shell/StateViews.tsx";
import { VIEW_EVENT } from "./cad/CadCanvas.tsx";
import { EDITOR_STATE_EVENT, type EditorState } from "./cad/editor.ts";

export interface AppProps {
  readonly services: Services;
  readonly initialPath?: string;
  readonly isMac?: boolean;
}

function useOnline(): boolean {
  const [online, setOnline] = useState(() =>
    typeof navigator === "undefined" ? true : navigator.onLine,
  );
  useEffect(() => {
    const on = () => setOnline(true);
    const off = () => setOnline(false);
    window.addEventListener("online", on);
    window.addEventListener("offline", off);
    return () => {
      window.removeEventListener("online", on);
      window.removeEventListener("offline", off);
    };
  }, []);
  return online;
}

export function App({ services, initialPath, isMac = false }: AppProps) {
  const [route, setRoute] = useState<Route>(() =>
    parseRoute(initialPath ?? window.location.pathname),
  );
  // Explicit tenant context: there is no default tenant (MOI §4.7).
  const [tenant, setTenant] = useState<TenantSummary | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [lastMessage, setLastMessage] = useState<string>("Ready.");
  const online = useOnline();
  // Kernel editor state (desktop): drives undo/redo/selection availability.
  const [editor, setEditor] = useState<EditorState | null>(null);
  useEffect(() => {
    const on = (e: Event) => setEditor((e as CustomEvent<EditorState>).detail);
    window.addEventListener(EDITOR_STATE_EVENT, on);
    return () => window.removeEventListener(EDITOR_STATE_EVENT, on);
  }, []);

  const navigate = useCallback((next: Route) => {
    setRoute(next);
    const path = routePath(next);
    if (window.location.pathname !== path)
      window.history.pushState(null, "", path);
  }, []);

  useEffect(() => {
    const onPop = () => setRoute(parseRoute(window.location.pathname));
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);

  const dispatcher = useMemo(
    () => new CommandDispatcher((i) => services.sendCommand(i)),
    [services],
  );

  // Undo depth, selection and dirty state come from the Rust editor session
  // (desktop). Without a kernel they stay false, so those commands are visibly
  // disabled with a reason.
  const ctx: CommandContext = useMemo(
    () => ({
      permissions: new Set(tenant === null ? [] : PERMISSION_IDS),
      projectOpen: route.name === "project",
      canUndo: editor?.can_undo ?? false,
      canRedo: editor?.can_redo ?? false,
      hasSelection: editor?.selection !== undefined && editor !== null,
      runningJob: false,
      offline: !online,
      dirty: editor?.dirty ?? false,
    }),
    [tenant, route.name, online, editor],
  );

  const run = useCallback(
    (id: CommandId, source: InvocationSource) => {
      const r = dispatcher.dispatch(id, ctx, source);
      setLastMessage(r.ok ? `Dispatched ${id}.` : r.reason);
      // View commands change only the camera: the canvas applies them locally.
      if (r.ok && id.startsWith("view.")) {
        window.dispatchEvent(
          new CustomEvent(VIEW_EVENT, { detail: r.invocation }),
        );
      }
    },
    [dispatcher, ctx],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((isMac ? e.metaKey : e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((o) => !o);
        return;
      }
      const target = e.target as HTMLElement | null;
      if (
        target !== null &&
        ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)
      )
        return;
      let shortcut: string;
      try {
        shortcut = shortcutFromEvent(e, isMac);
      } catch {
        return;
      }
      const id = DEFAULT_PROFILE.bindings[shortcut];
      if (id !== undefined) {
        e.preventDefault();
        run(id, "shortcut");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [isMac, run]);

  const needsTenant =
    route.name === "projects" ||
    route.name === "project" ||
    route.name === "admin";
  let page;
  if (route.name === "login")
    page = <LoginPage onContinue={() => navigate({ name: "tenant" })} />;
  else if (route.name === "tenant" || (needsTenant && tenant === null))
    page = (
      <TenantPage
        services={services}
        autoSelect={services.simple === true}
        onSelect={(t) => {
          setTenant(t);
          navigate(route.name === "tenant" ? { name: "projects" } : route);
        }}
      />
    );
  else if (route.name === "projects" && tenant !== null)
    page = (
      <ProjectsPage services={services} tenant={tenant} navigate={navigate} />
    );
  else if (route.name === "project" && tenant !== null)
    page = (
      <ProjectPage
        services={services}
        tenant={tenant}
        projectId={route.projectId}
        step={route.step}
        navigate={navigate}
        ctx={ctx}
        run={run}
      />
    );
  else if (route.name === "admin")
    page = (
      <EmptyState
        title="Administration"
        detail="Tenant administration arrives with P1-032."
      />
    );
  else
    page = (
      <EmptyState
        title="Page not found"
        detail="This address does not match a known screen."
      />
    );

  return (
    <div className="app">
      <header className="topbar">
        <button
          type="button"
          className="brand"
          aria-label="Pattern CAD — new pattern"
          onClick={() =>
            navigate({ name: tenant === null ? "tenant" : "projects" })
          }
        >
          <BrandMark />
          <span className="brand-name">Pattern CAD</span>
        </button>
        <span className="tenant">
          {services.simple
            ? ""
            : tenant === null
              ? "No organisation selected"
              : tenant.displayName}
        </span>
        <button
          type="button"
          className="ghost commands"
          onClick={() => setPaletteOpen(true)}
        >
          Commands <kbd>{isMac ? "⌘K" : "Ctrl+K"}</kbd>
        </button>
      </header>
      <main className="page">{page}</main>
      <StatusBar online={online} dirty={ctx.dirty} message={lastMessage} />
      {paletteOpen && (
        <CommandPalette
          ctx={ctx}
          onRun={(id) => {
            setPaletteOpen(false);
            run(id, "palette");
          }}
          onClose={() => setPaletteOpen(false)}
        />
      )}
    </div>
  );
}

/** A tailor's needle crossing a stitched seam line: the Pattern CAD mark. */
function BrandMark() {
  return (
    <svg className="brand-mark" viewBox="0 0 32 32" aria-hidden="true">
      <circle
        cx="16"
        cy="16"
        r="13"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.2"
        strokeDasharray="2.4 2.2"
      />
      <path
        d="M7 25 L24 8"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
      />
      <ellipse
        cx="22.6"
        cy="9.4"
        rx="1.4"
        ry="0.6"
        transform="rotate(-45 22.6 9.4)"
        fill="var(--bg)"
      />
      <path
        d="M24 8 C 28 12, 20 18, 26 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="0.9"
      />
    </svg>
  );
}
