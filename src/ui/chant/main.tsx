import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { initChimera } from "@chimera/wasm/chimera.ts";

async function boot() {
  await initChimera();
  const { ChantShowPage } = await import("./ChantShowPage.tsx");

  const params = new URLSearchParams(window.location.search);
  const id = params.get("chant") ?? "Guanju";

  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <ChantShowPage id={id} />
    </StrictMode>
  );
}

boot().catch((err) => {
  console.error(err);
  document.body.innerHTML =
    '<pre style="color:#f66;padding:24px;font-family:monospace">' +
    String(err) +
    "</pre>";
});