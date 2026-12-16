/**
 * A sealing call asks the mesh to wake what is parked, out of a wake
 * file's reach, on the hyphae it sealed, and says whom the mesh asked.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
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

/** Have a mesh on the bus that asked these and could not ask those. */
function meshAsks(asked: string[], refused: string[] = []): void {
	pi.events.on(SEALED_PARKS_ASK, (data: unknown) => {
		if (!isSealedParksAsk(data)) return;
		data.asked = [...asked];
		data.refused = [...refused];
	});
}

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "far-parks-"));
	pi = fakePi();
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

describe("a call that seals a hypha", () => {
	it("asks the mesh of the hypha it sealed, and says whom it asked", async () => {
		meshAsks(["TERN"]);
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, pi, fakeCtx(), params);
		succeeded(await run({ action: "create", title: "Sealed With One Far" }));
		const id = state.questId ?? "";

		const answer = succeeded(await run({ action: "conclude", id }));

		expect(asks()).toEqual([
			{ ids: [id], how: "concluded", asked: ["TERN"], refused: [] },
		]);
		expect(answer.message).toContain(
			" Asked its one session parked where its node wakes it (TERN) to end: woken for the ask, it ends itself two looks after its line.",
		);
	});

	it("says nothing more where the mesh found none parked so", async () => {
		meshAsks([]);
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, pi, fakeCtx(), params);
		succeeded(await run({ action: "create", title: "Sealed With None Far" }));
		const id = state.questId ?? "";

		const answer = succeeded(
			await run({ action: "retire", id, reason: "over" }),
		);

		expect(asks()).toEqual([
			{ ids: [id], how: "retired", asked: [], refused: [] },
		]);
		expect(answer.message).not.toContain("Asked its");
	});

	it("asks nothing for a document that ends, which parks no session", async () => {
		meshAsks(["TERN"]);
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, pi, fakeCtx(), params);
		succeeded(await run({ action: "create", title: "Its Plan Ends" }));
		succeeded(await run({ action: "think", kind: "plan", note: "x" }));
		succeeded(await run({ action: "draft", title: "A Plan" }));

		const answer = succeeded(await run({ action: "conclude" }));

		expect(asks()).toEqual([]);
		expect(answer.message).not.toContain("Asked its");
	});

	it("asks nothing in a dry run, which sealed nothing", async () => {
		meshAsks(["TERN"]);
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, pi, fakeCtx(), params);
		succeeded(await run({ action: "create", title: "Only Looked At" }));
		const id = state.questId ?? "";

		await run({ action: "conclude", id, dryRun: true });

		expect(asks()).toEqual([]);
	});
});
