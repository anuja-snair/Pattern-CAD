/** Shared route map (Phase 1 "Screen and Navigation Specification"). */

export const PROJECT_STEPS = [
  { step: "brief", title: "Describe", owner: "M3/M2", issue: "SPIKE-003" },
  { step: "measurements", title: "Measurements", owner: "M2", issue: "P1-044" },
  { step: "style", title: "Style", owner: "M2/M3", issue: "P1-045" },
  { step: "generation", title: "Generate", owner: "M2/M3", issue: "P1-046" },
  { step: "pattern", title: "Pattern", owner: "M1", issue: "P1-041" },
  { step: "validation", title: "Validate", owner: "M1/M2", issue: "P1-051" },
  { step: "approval", title: "Approve", owner: "M4/M2", issue: "P1-047" },
  { step: "export", title: "Export", owner: "M1", issue: "P1-050" },
  { step: "fit-case", title: "Fit Case", owner: "M2/M3", issue: "Phase 2" },
] as const;

export type ProjectStep = (typeof PROJECT_STEPS)[number]["step"];

export type Route =
  | { readonly name: "login" }
  | { readonly name: "tenant" }
  | { readonly name: "projects" }
  | { readonly name: "project"; readonly projectId: string; readonly step: ProjectStep }
  | { readonly name: "admin"; readonly section: string }
  | { readonly name: "not_found"; readonly path: string };

const STEP_SET: ReadonlySet<string> = new Set(PROJECT_STEPS.map((s) => s.step));
const ID = /^[0-9a-f-]{36}$/;

export function parseRoute(pathname: string): Route {
  const parts = pathname.split("/").filter((p) => p.length > 0);
  if (parts.length === 0) return { name: "projects" };
  const [head, id, step, ...rest] = parts;
  if (parts.length === 1 && head === "login") return { name: "login" };
  if (parts.length === 1 && head === "tenant") return { name: "tenant" };
  if (parts.length === 1 && head === "projects") return { name: "projects" };
  if (head === "admin") return { name: "admin", section: parts.slice(1).join("/") || "overview" };
  if (head === "projects" && id !== undefined && ID.test(id) && rest.length === 0) {
    const s = step ?? "brief";
    if (STEP_SET.has(s)) return { name: "project", projectId: id, step: s as ProjectStep };
  }
  return { name: "not_found", path: pathname };
}

export function routePath(route: Route): string {
  switch (route.name) {
    case "login":
      return "/login";
    case "tenant":
      return "/tenant";
    case "projects":
      return "/projects";
    case "project":
      return `/projects/${route.projectId}/${route.step}`;
    case "admin":
      return `/admin/${route.section}`;
    case "not_found":
      return route.path;
  }
}
