/**
 * A quest the person asked for does not conclude on a merge: what it
 * merged that is not on a machine they work at is open, and holds the
 * conclude for their word as anything open does.
 *
 * Joel, 14 December: «i don't have to state my approval of conclusion
 * when it is literally delivered, i just don't like undelivered things
 * being closed without me having a say». Until 16 December the seal
 * counted nothing of delivery, so a quest whose plan was checked and
 * whose changes were merged concluded with nothing of it on a machine
 * of theirs. The machine's node says what each of their machines is
 * built from, so the conclude asks it, and holds a change against the
 * point of trunk that build holds.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { tellHeldThrough } from "../../../../lib/guardian/wanted.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
} from "../../../../lib/mesh/looks/own-landed.ts";
import {
	keepOfCommit,
	trunkHeldDir,
} from "../../../../lib/mesh/looks/trunk-held.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { aHomeEachCase, rowsHeard } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";

type Asked = Parameters<typeof handle>[3];

const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const PULL = "https://github.com/acme/widgets/pull/51";

aHomeEachCase("quest-undelivered-");

let root: string;
let sockets: string;
let node: Server | undefined;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-undelivered-quests-"));
	sockets = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "und-"));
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
 * A quest the person asked for, made and loaded in a session whose
 * rows are `shown` to them or not, with a change of its merged onto
 * main at `mergedAt`.
 */
const quest = async (mergedAt: number, shown = true) => {
	const sessionManager = SessionManager.inMemory(root);
	sessionManager.appendMessage({
		role: "user",
		content: "make it so",
		timestamp: Date.now(),
	});
	const ctx = {
		cwd: root,
		hasUI: false,
		sessionManager,
	} as unknown as Parameters<typeof handle>[2];
	const state = createQuestState({ questsRoot: join(root, "quests") });
	const { row } = rowsHeard(shown);
	tellHeldThrough(ctx, () => {});
	const act = (asked: Asked) => handle(state, fakePi(), ctx, asked);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	const looks = ownChangesBeside(stateDir("looks"));
	keepProposed(looks, id, [PULL]);
	const change = ownChanges(looks, id).find((one) => one.url === PULL);
	if (change === undefined) throw new Error("the change is not kept");
	keepStands(change, {
		state: "merged",
		mergedAt,
		onTrunk: true,
		base: "main",
		readAt: NOON,
	});
	const concludes = () => act({ action: "conclude", id });
	return { state, concludes, row };
};

describe("concluding a quest of theirs that merged a change", () => {
	it("is held where the change is not on their machine, named with the machine", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const held = await concludes();

		expect(held.ok).toBe(false);
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: "Held for your word: concluding the quest Calm Water, with 1 change merged and not yet on kestrel (widgets#51)",
		});
	});

	it("concludes on no word of theirs once their machine's build holds the merge", async () => {
		await kestrelHolds(NOON);
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).not.toContain("merged");
		expect(row(), "a row was raised for a quest delivered").toBeUndefined();
	});

	it("concludes where no node answers, saying the merge is all that is known", async () => {
		const { state, concludes, row } = await quest(NOON - MINUTE);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			"Whether 1 change it merged is on a machine of the person's could not be read here",
		);
		expect(row(), "a row was raised nothing could close").toBeUndefined();
	});
});

describe("concluding a quest that merged a change, where nothing holds it", () => {
	it("concludes, saying what it merged that is not delivered", async () => {
		await kestrelHolds(NOON - 5 * MINUTE);
		const { state, concludes } = await quest(NOON - MINUTE, false);

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			"It concluded with 1 change merged and not yet on kestrel (widgets#51): merged, not delivered.",
		);
	});
});
