/**
 * A session spawned for the fence's first stage is listed by its id as
 * it starts (extensions/shell-workflow/listed-by-id.ts), by the token
 * its own conversation was handed: in a host that is the
 * conversation's environment, never the host's own.
 */

import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { listById } from "../../../extensions/shell-workflow/listed-by-id.ts";
import { installHost } from "../../../lib/core/session/index.ts";
import type { Unlisted } from "../../../lib/internal/fence/fence-log.ts";
import {
	listedForStage,
	listSpawnForStage,
	STAGE_VARIABLE,
} from "../../../lib/internal/fence/fence-stage.ts";
import { offerShellEnvironment } from "../../../lib/internal/shell/environment.ts";
import { sessionHost } from "../../support/session-host.ts";

const SESSION = "11111111-1111-4111-8111-111111111111";
const HYPHA = "QEST-20261218-KESTRL";

/** The context a session's start is given, as far as it names it. */
const ctx = { sessionManager: { getSessionId: () => SESSION } };

let folder = "";
let removeHost: (() => void) | undefined;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "listed-by-id-"));
	// Whatever runs the tests may itself be a listed spawn.
	vi.stubEnv(STAGE_VARIABLE, "");
});

afterEach(() => {
	removeHost?.();
	removeHost = undefined;
	vi.unstubAllEnvs();
	rmSync(folder, { recursive: true, force: true });
});

/** Whether the stage lists `SESSION` by its id, said as an expect reads. */
function listing(): { byId: boolean } {
	return { byId: listedForStage(SESSION, folder) };
}

/** Install a host, answering the environment of its conversation. */
function hostHolding(session: string) {
	const { host } = sessionHost({ pid: process.pid, startedAt: Date.now() });
	removeHost = installHost(host);
	return host.env(session);
}

describe("a staged spawn's listing by its id", () => {
	it("lists a host's conversation by the token its own environment names", () => {
		const own = hostHolding(SESSION);
		own.set(STAGE_VARIABLE, listSpawnForStage("a spawn", folder));

		listById(ctx, { folder });

		expect(listing()).toEqual({ byId: true });
	});

	it("lists no conversation by a token its host's own environment names", () => {
		hostHolding(SESSION);
		vi.stubEnv(STAGE_VARIABLE, listSpawnForStage("the host's", folder));

		listById(ctx, { folder });

		expect(listing()).toEqual({ byId: false });
	});

	it("lists a pi of its own by the token its process's environment names", () => {
		vi.stubEnv(STAGE_VARIABLE, listSpawnForStage("a spawn", folder));

		listById(ctx, { folder });

		expect(listing()).toEqual({ byId: true });
	});

	it("says a listing that failed with the session's own hypha, in a host", () => {
		const own = hostHolding(SESSION);
		own.set(STAGE_VARIABLE, listSpawnForStage("a spawn", folder));
		offerShellEnvironment("quest", () => ({ PI_QUEST: HYPHA }), SESSION);
		// A folder where its listing is written whole first: the write fails.
		mkdirSync(join(folder, `${SESSION}.json.writing`));
		const said: Unlisted[] = [];

		listById(ctx, { folder, record: (unlisted) => said.push(unlisted) });

		expect(said).toEqual([
			{ kind: "id", session: SESSION, quest: HYPHA, error: "EISDIR" },
		]);
	});
});
