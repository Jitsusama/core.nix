// pi as the host runs it lets go of a session its runtime switched away from,
// though work begun there keeps that session's extension context, API and
// bus, as a background command keeps them across a rollover. Unpatched, the
// stale context's runner, the getters it copied, the runtime's bound actions
// and the servers' registry's listener each keep the session, with its log's
// manager and every entry read from it, until the work ends.
// Run as: node --expose-gc THIS PI_ROOT
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2]);
const pi = await import(pathToFileURL(join(root, "dist/index.js")).href);
const top = mkdtempSync(join(tmpdir(), "pi-hosted-sessions-it-left-"));
const agentDir = join(top, "agent");
process.env.PI_CODING_AGENT_DIR = agentDir;

// What work begun in a session keeps of it, and a weak reference to the
// first session's manager, which only a holder of that session keeps alive.
const keptByWork = [];
let firstManager;
const probe = (api) => {
  api.on("session_start", (_event, ctx) => {
    keptByWork.push({ ctx, api, bus: api.events });
    firstManager ??= new WeakRef(ctx.sessionManager);
  });
};

const createRuntime = async ({ cwd, sessionManager, sessionStartEvent }) => {
  const services = await pi.createAgentSessionServices({
    cwd,
    agentDir,
    resourceLoaderOptions: {
      extensionFactories: [probe],
      noExtensions: true,
      noSkills: true,
      noPromptTemplates: true,
      noThemes: true,
    },
  });
  const made = await pi.createAgentSessionFromServices({
    services,
    sessionManager,
    sessionStartEvent,
  });
  return { ...made, services, diagnostics: services.diagnostics };
};

try {
  const runtime = await pi.createAgentSessionRuntime(createRuntime, {
    cwd: top,
    agentDir,
    sessionManager: pi.SessionManager.create(top, join(top, "sessions")),
  });
  await runtime.session.bindExtensions({});
  await runtime.newSession();
  await runtime.session.bindExtensions({});
  assert.equal(keptByWork.length, 2, "the probe didn't see both sessions start");
  // Only the first session's handles stay kept, as a job begun there keeps them.
  keptByWork.length = 1;

  for (let round = 0; round < 6; round += 1) {
    globalThis.gc();
    await new Promise((settle) => setTimeout(settle, 50));
  }

  assert.throws(
    () => keptByWork[0].ctx.sessionManager,
    "the context kept from the first session still worked",
  );
  assert.equal(
    firstManager.deref(),
    undefined,
    "pi holds the session it switched away from through the context work kept",
  );
  await runtime.dispose();
} finally {
  rmSync(top, { recursive: true, force: true });
}
