import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import { nativeSink } from "./nativeBridge.ts";
import { isTauri } from "./nativeBridge.ts";
import {
  demoServices,
  detectEvaluation,
  devApiServices,
  type Services,
} from "./services.ts";
import "@fontsource/cormorant-garamond/500.css";
import "@fontsource/cormorant-garamond/600.css";
import "@fontsource/jost/400.css";
import "@fontsource/jost/500.css";
import "./styles.css";

/**
 * Development builds may point at a local control plane. Other browser builds
 * use a private evaluation install when they are served by one (SPIKE-004),
 * otherwise the read-only demo. Production identity arrives with R-0009.
 */
async function services(): Promise<Services> {
  const env = import.meta.env;
  const sink = nativeSink(() => {});
  if (
    env.DEV &&
    typeof env.VITE_PATTERN_DEV_API === "string" &&
    env.VITE_PATTERN_DEV_API !== ""
  ) {
    return devApiServices(
      {
        baseUrl: env.VITE_PATTERN_DEV_API,
        tenantId: String(env.VITE_PATTERN_DEV_TENANT ?? ""),
        actorId: String(env.VITE_PATTERN_DEV_ACTOR ?? ""),
        roles: String(
          env.VITE_PATTERN_DEV_ROLES ?? "pattern_maker,measurement_operator",
        ),
      },
      sink,
    );
  }
  if (!isTauri()) {
    const ev = await detectEvaluation();
    if (ev !== null) {
      return devApiServices(
        {
          baseUrl: "",
          tenantId: ev.tenant_id,
          actorId: ev.actor_id,
          roles: ev.roles,
          displayName: ev.display_name,
          simple: ev.mode === "workstation",
        },
        sink,
      );
    }
  }
  return demoServices(sink);
}

const root = document.getElementById("root");
if (root === null) throw new Error("#root missing");
const reactRoot = createRoot(root);
void services().then((s) =>
  reactRoot.render(
    <StrictMode>
      <App services={s} />
    </StrictMode>,
  ),
);
