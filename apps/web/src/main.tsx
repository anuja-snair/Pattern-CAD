import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import { nativeSink } from "./nativeBridge.ts";
import { demoServices, devApiServices } from "./services.ts";
import "./styles.css";

/** Development builds may point at a local control plane (never production builds). */
function services() {
  const env = import.meta.env;
  if (env.DEV && typeof env.VITE_PATTERN_DEV_API === "string" && env.VITE_PATTERN_DEV_API !== "") {
    return devApiServices(
      {
        baseUrl: env.VITE_PATTERN_DEV_API,
        tenantId: String(env.VITE_PATTERN_DEV_TENANT ?? ""),
        actorId: String(env.VITE_PATTERN_DEV_ACTOR ?? ""),
        roles: String(env.VITE_PATTERN_DEV_ROLES ?? "pattern_maker,measurement_operator"),
      },
      nativeSink(() => {}),
    );
  }
  return demoServices(nativeSink(() => {}));
}

const root = document.getElementById("root");
if (root === null) throw new Error("#root missing");
createRoot(root).render(
  <StrictMode>
    <App services={services()} />
  </StrictMode>,
);
