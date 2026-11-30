// pi reads the idle timeout core declares for it, by the name core writes
// it under, from its own settings file: a name pi didn't know would leave a
// model call slow to start answering cut at pi's own default.
// Run as: node THIS PI_ROOT SETTINGS_JSON
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2]);
const declared = JSON.parse(readFileSync(process.argv[3], "utf8"));
// The coding agent sits beside its libraries in an installed tree, or is the
// tree itself where the package was installed from its own workspace.
const settingsModule = [
  `${root}/node_modules/@earendil-works/pi-coding-agent/dist/core/settings-manager.js`,
  `${root}/packages/coding-agent/dist/core/settings-manager.js`,
  `${root}/dist/core/settings-manager.js`,
].find((path) => existsSync(path));
assert.ok(settingsModule, `no settings manager under ${root}`);
const { SettingsManager } = await import(pathToFileURL(settingsModule).href);

assert.equal(typeof declared.httpIdleTimeoutMs, "number", "core declares no idle timeout for pi");
const agent = mkdtempSync(join(tmpdir(), "pi-agent-"));
writeFileSync(join(agent, "settings.json"), JSON.stringify(declared));

assert.equal(
  SettingsManager.create(agent, agent).getHttpIdleTimeoutMs(),
  declared.httpIdleTimeoutMs,
  "pi doesn't read the idle timeout core declares",
);
