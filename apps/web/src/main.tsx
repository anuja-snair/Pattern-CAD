import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import { nativeSink } from "./nativeBridge.ts";
import { demoServices } from "./services.ts";
import "./styles.css";

const root = document.getElementById("root");
if (root === null) throw new Error("#root missing");
createRoot(root).render(
  <StrictMode>
    <App services={demoServices(nativeSink(() => {}))} />
  </StrictMode>,
);
