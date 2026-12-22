import { copyFileSync, existsSync } from "node:fs";
import { resolve } from "node:path";

const projectRoot = resolve(import.meta.dir, "..");
const officialRoot = process.env.CHIMERA_OFFICIAL
  ? resolve(process.env.CHIMERA_OFFICIAL)
  : resolve(projectRoot, "../chimera-vocal-synth-main");

const build = Bun.spawnSync(
  ["cargo", "build", "-p", "chimera-wasm", "--release", "--target", "wasm32-unknown-unknown"],
  { cwd: officialRoot, stdout: "inherit", stderr: "inherit" }
);
if (build.exitCode !== 0) process.exit(build.exitCode);

const built = resolve(
  officialRoot,
  "target/wasm32-unknown-unknown/release/chimera_wasm.wasm"
);
const bundled = resolve(officialRoot, "src/wasm/chimera.wasm");
if (!existsSync(built)) throw new Error("chimera-wasm build produced no wasm file");
copyFileSync(built, bundled);
console.log("CHIMERA wasm updated:", bundled);
