/**
 * A sealing call asks the mesh to wake what is parked, out of a wake
 * file's reach, on the hyphae it sealed, and says whom the mesh sent
 * the ask and whom nothing reached.
 */

import {
	existsSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { harnessLogPath } from "../../../../lib/internal/quest/documents/harness-log.ts";
import { writeParked } from "../../../../lib/internal/session/park.ts";
import {
	type FarPark,
	isSealedParksAsk,
	SEALED_PARKS_ASK,
} from "../../../../lib/internal/session/sealed-parks.ts";
import { type FakePi, fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();
let pi: FakePi;

function fakeCtx() {
	return {
		cwd: tmpRoot,
		sessionManager: {
			getSessionId: () => undefined,
			isPersisted: () => false,
			getEntries: () => [],
		},
	} as unknown as Parameters<typeof handle>[2];
}

/** What was asked of the mesh, in the order asked. */
function asks(): unknown[] {
	return pi.recorded.emitted
		.filter(([channel]) => channel === SEALED_PARKS_ASK)
		.map(([, ask]) => ask);
}

/** A session the mesh sent the ask, parked on the first hypha asked of. */
const tern = (hypha: string): FarPark => ({
	session: "s-tern",
	name: "TERN",
	hypha,
});

/** Have a mesh on the bus that sends TERN, on the first id, the ask. */
function meshSendsTern(): void {
	pi.events.on(SEALED_PARKS_ASK, (data: unknown) => {
		if (!isSealedParksAsk(data)) return;
		data.asked = [tern(data.ids[0] ?? "")];
		data.refused = [];
	});
}

/** A state on a fresh root, and a call on it. */
function calling() {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, pi, fakeCtx(), params);
	return { state, run };
}

/** What the hypha's own log holds, or nothing where none was written. */
function logged(id: string): string {
	const path = harnessLogPath(join(tmpRoot, "quests", id));
	return existsSync(path) ? readFileSync(path, "utf8") : "";
}

const SENT =
	"Sent TERN, parked with it where only a message wakes it, the ask to end: once woken it ends itself, within about four minutes.";

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "far-parks-"));
	// Markers are read from this machine's state, which a case keeps its own.
	vi.stubEnv("XDG_STATE_HOME", join(tmpRoot, "state"));
	pi = fakePi();
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

describe("a call that seals a hypha", () => {
	it("asks the mesh of the hypha it sealed, says whom it sent the ask and keeps that in its log", async () => {
		meshSendsTern();
		const { state, run } = calling();
		succeeded(await run({ action: "create", title: "Sealed With One Far" }));
		const id = state.questId ?? "";

		const answer = succeeded(await run({ action: "conclude", id }));

		expect(asks()).toEqual([
			{ ids: [id], how: "concluded", asked: [tern(id)], refused: [] },
		]);
		expect(answer.message).toContain(` ${SENT}`);
		expect(logged(id)).toContain(SENT);
	});

	it("says nothing more where the mesh found none parked so", async () => {
		pi.events.on(SEALED_PARKS_ASK, (data: unknown) => {
			if (!isSealedParksAsk(data)) return;
			data.asked = [];
			data.refused = [];
		});
		const { state, run } = calling();
		succeeded(await run({ action: "create", title: "Sealed With None Far" }));
		const id = state.questId ?? "";

		const answer = succeeded(
			await run({ action: "retire", id, reason: "over" }),
		);

		expect(asks()).toEqual([
			{ ids: [id], how: "retired", asked: [], refused: [] },
		]);
		expect(answer.message).not.toContain("Sent ");
	});

	it("asks nothing for a document that ends, which parks no session", async () => {
		meshSendsTern();
		const { run } = calling();
		succeeded(await run({ action: "create", title: "Its Plan Ends" }));
		succeeded(await run({ action: "think", kind: "plan", note: "x" }));
		succeeded(await run({ action: "draft", title: "A Plan" }));

		const answer = succeeded(await run({ action: "conclude" }));

		expect(asks()).toEqual([]);
		expect(answer.message).not.toContain("Sent ");
	});

	it("asks nothing in a dry run, which sealed nothing", async () => {
		meshSendsTern();
		const { state, run } = calling();
		succeeded(await run({ action: "create", title: "Only Looked At" }));
		const id = state.questId ?? "";

		await run({ action: "conclude", id, dryRun: true });

		expect(asks()).toEqual([]);
	});

	it("asks nothing again of a hypha it finds sealed already, in a dry run or not", async () => {
		meshSendsTern();
		const { state, run } = calling();
		succeeded(await run({ action: "create", title: "Sealed Once" }));
		const id = state.questId ?? "";
		succeeded(await run({ action: "conclude", id }));
		expect(asks().length, "the call that sealed it asked").toBe(1);

		await run({ action: "conclude", id });
		await run({ action: "retire", id, reason: "again" });
		await run({ action: "conclude", id, dryRun: true });

		expect(asks().length, "no call after it asks again").toBe(1);
	});

	it("asks only of what a batch sealed, each said under its own id", async () => {
		meshSendsTern();
		const { state, run } = calling();
		succeeded(await run({ action: "create", title: "Sealed Before" }));
		const before = state.questId ?? "";
		succeeded(await run({ action: "conclude", id: before }));
		succeeded(await run({ action: "create", title: "Sealed In The Batch" }));
		succeeded(await run({ action: "create", title: "Sealed With It" }));
		// A session stays on the hypha it extends, so the two made after
		// are read from the root, in the order of their ids.
		const [first = "", second = ""] = readdirSync(join(tmpRoot, "quests"))
			.filter((name) => name.startsWith("QEST-") && name !== before)
			.sort();
		expect(second, "two were made beside the sealed one").not.toBe("");

		const answer = succeeded(
			await run({ action: "conclude", id: `${before},${first},${second}` }),
		);

		expect(asks().at(-1)).toEqual({
			ids: [first, second],
			how: "concluded",
			asked: [tern(first)],
			refused: [],
		});
		expect(answer.message).toContain(` ${first}: ${SENT}`);
		expect(logged(first)).toContain(SENT);
		expect(logged(second)).not.toContain("Sent ");
	});

	it("says whom it could not ask where nobody keeps the mesh and a session is parked on it for a message alone", async () => {
		const { state, run } = calling();
		succeeded(await run({ action: "create", title: "Sealed With No Mesh" }));
		const id = state.questId ?? "";
		writeParked({
			session: "s-skiff",
			sessionFile: "/logs/s-skiff.jsonl",
			cwd: "/src",
			addresses: ["SKIFF"],
			quest: id,
			parkedAt: "2026-12-16T13:40:00.000Z",
			pid: 4243,
			wake: "",
		});

		const answer = succeeded(await run({ action: "conclude", id }));

		const could =
			"Could not ask SKIFF, parked with it where only a message wakes it, since no mesh is kept here to send it by: it stays parked until a message wakes it, and ends itself then.";
		expect(answer.message).toContain(` ${could}`);
		expect(logged(id)).toContain(could);
	});
});
