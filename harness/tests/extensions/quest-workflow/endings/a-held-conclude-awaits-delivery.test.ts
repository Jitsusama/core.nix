/**
 * A conclude of the person's hypha that is held by an undelivered
 * merge alone is kept beside its record, so the machine's turn at
 * hyphae nobody is on can conclude it once the merge is delivered:
 * its session asked for the conclude and need not wait to ask again.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { concludeAwaits } from "../../../../lib/mesh/looks/delivered.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepOfCommit,
	trunkHeldDir,
} from "../../../../lib/mesh/looks/trunk-held.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const PULL = "https://github.com/acme/widgets/pull/51";

aHomeEachCase("quest-awaits-delivery-");

let root: string;
let sockets: string;
let node: Server | undefined;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-awaits-delivery-quests-"));
	sockets = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "awd-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
	// No node of the machine's own is asked: each case names the one it has.
	vi.stubEnv("XDG_RUNTIME_DIR", join(sockets, "none"));
});

afterEach(async () => {
	await new Promise<void>((closed) =>
		node ? node.close(() => closed()) : closed(),
	);
	node = undefined;
	rmSync(root, { recursive: true, force: true });
	rmSync(sockets, { recursive: true, force: true });
	vi.restoreAllMocks();
});

/**
 * A node that says the machine kestrel is built from a commit whose
 * build holds the widgets' trunk as of `made`, reached as a worker
 * machine reaches its node.
 */
async function kestrelHolds(made: number): Promise<void> {
	const answer = JSON.stringify({
		Ok: {
			Machines: [{ name: "kestrel", built_from: { commit: COMMIT, since: 1 } }],
		},
	});
	const server = createServer((client) => {
		client.on("error", () => client.destroy());
		client.on("data", () => client.end(`${answer}\n`));
	});
	node = server;
	const path = join(sockets, "node.sock");
	await new Promise<void>((listening) => server.listen(path, listening));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", path);
	keepOfCommit(trunkHeldDir(), COMMIT, "github.com/acme/widgets", made, NOON);
}

/**
 * A hypha the person asked for, made and loaded in a session of
 * theirs, with a change of its merged onto main a minute before
 * noon.
 */
const theirs = async () => {
	const { state, act } = theirSession(root, ["make it so"], true);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	keepStanding(ownChangesBeside(stateDir("looks")), id, PULL, {
		state: "merged",
		mergedAt: NOON - MINUTE,
		onTrunk: true,
		base: "main",
		readAt: NOON,
	});
	const awaits = () =>
		concludeAwaits(ownChangesBeside(stateDir("looks")), id, [PULL]);
	return { state, act, id, awaits };
};

describe("a conclude of their hypha that merged a change", () => {
	it("is kept as awaiting delivery where the undelivered merge alone holds it", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, act, id, awaits } = await theirs();

		const held = await act({ action: "conclude", id });

		expect(held).toMatchObject({ ok: false });
		expect(state.questStatus).toBe("active");
		expect(awaits(), "the held conclude is kept for delivery").toBe(true);
	});

	it("is not kept where something else is open beside the merge", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { act, id, awaits } = await theirs();
		keepStanding(
			ownChangesBeside(stateDir("looks")),
			id,
			"https://github.com/acme/widgets/pull/52",
			{ state: "open", readAt: NOON },
		);

		const held = await act({ action: "conclude", id });

		expect(held).toMatchObject({ ok: false });
		expect(awaits(), "a conclude delivery can't complete is kept").toBe(false);
	});

	it("is forgotten where a later conclude of it is held by something else", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { act, id, awaits } = await theirs();
		await act({ action: "conclude", id });
		keepStanding(
			ownChangesBeside(stateDir("looks")),
			id,
			"https://github.com/acme/widgets/pull/52",
			{ state: "open", readAt: NOON },
		);

		const held = await act({ action: "conclude", id });

		expect(held).toMatchObject({ ok: false });
		expect(awaits(), "the earlier held conclude still stands").toBe(false);
	});

	it("is not kept where the merge is delivered and the conclude goes on", async () => {
		await kestrelHolds(NOON);
		const { state, act, id, awaits } = await theirs();

		succeeded(await act({ action: "conclude", id }));

		expect(state.questStatus).toBe("concluded");
		expect(awaits(), "a conclude that went on is kept").toBe(false);
	});
});
