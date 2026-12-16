/**
 * A session whose leaf moves in its tree, behind the entry its log
 * last kept its senses or its groups in, keeps them again on the
 * branch it moved to. A start reads only the branch it is handed, so
 * one after such a move would otherwise read what the session held
 * before it said the sense or joined the group, or nothing at all.
 */
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	HEARD_CARRIED,
	SENSES_CARRIED,
} from "../../../extensions/mesh-workflow/peer/start-presence.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { HEARD_KEPT, heardToKeep } from "../../../lib/mesh/heard-kept.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import type { Sense } from "../../../lib/mesh/sense.ts";
import { SENSES_KEPT, sensesToKeep } from "../../../lib/mesh/senses-kept.ts";
import {
	fixture,
	noNode,
	ownPresence,
	session,
	startSession,
} from "./support/mesh.ts";

/** The unit a sense this test's conversation says names. */
const WANTED = "changes/git.example/jsama/tern/14 on=state";

/** A sense a session said on 9 December, before entries named theirs. */
const SAID: Sense = {
	id: "sense@2026-12-09T17:00:00.000Z",
	kind: "sense",
	since: "2026-12-09T17:00:00.000Z",
	said: "changes/git.example/jsama/tern/12 on=state",
};

/** A log's entries naming no session, as each was kept before 16 December. */
const unnamedOn = (machine: string) => [
	{
		type: "custom",
		customType: SENSES_KEPT,
		data: sensesToKeep([SAID], machine),
	},
	{
		type: "custom",
		customType: HEARD_KEPT,
		data: heardToKeep(["#harness"], [], machine),
	},
];

type Logged = readonly { type: string; data: unknown }[];

/** What the session kept under `type`, in order, less when it wrote each. */
const keptOf = (entries: Logged, type: string) =>
	entries
		.filter((one) => one.type === type)
		.map(({ data }) =>
			typeof data === "object" ? { ...data, at: undefined } : data,
		);

/** Entries the session wrote, as a later reader of its log finds them. */
const asLogged = (entries: Logged) =>
	entries.map(({ type, data }) => ({
		type: "custom",
		customType: type,
		data,
	}));

/** The context pi hands a handler once the leaf stands on `branch`. */
const movedTo = (branch: readonly unknown[]) => ({
	sessionManager: { getBranch: () => branch },
});

/** A session that said a sense and joined a group, its log keeping both. */
async function holding(env: NodeJS.ProcessEnv) {
	const started = await startSession(env);
	await started.tools
		.get("mesh_sense")
		?.execute("call-1", { action: "want", said: WANTED });
	await started.tools.get("mesh_join")?.execute("call-2", { group: "#skynet" });
	return started;
}

describe("what a session's log keeps, once its leaf has moved", () => {
	it("is kept again on a branch that holds none of it", async () => {
		const env = noNode();
		const { entries, fire } = await holding(env);
		const senses = keptOf(entries, SENSES_KEPT).at(-1);
		const heard = keptOf(entries, HEARD_KEPT).at(-1);
		const before = entries.length;

		await fire("session_tree", {}, movedTo([]));

		const since = entries.slice(before);
		expect(keptOf(since, SENSES_KEPT), "its senses, as it holds them").toEqual([
			senses,
		]);
		expect(keptOf(since, HEARD_KEPT), "its groups, as it holds them").toEqual([
			heard,
		]);
		expect(senses).toMatchObject({
			senses: [expect.objectContaining({ said: WANTED })],
			machine: thisMachine(env),
			session,
		});
		expect(heard).toMatchObject({ joined: ["#skynet"], session });
	});

	it("is not written again where the branch moved to keeps it already", async () => {
		const env = noNode();
		const { entries, fire } = await holding(env);
		const before = entries.length;

		await fire("session_tree", {}, movedTo(asLogged(entries)));

		expect(entries.slice(before)).toEqual([]);
	});

	it("is read by the next start, though the entry that kept it was left behind", async () => {
		const env = noNode();
		const first = await holding(env);
		const before = first.entries.length;
		await first.fire("session_tree", {}, movedTo([]));
		createPresences(join(fixture.paths.mesh, "presence")).forget(session);

		const again = await startSession(
			env,
			{},
			asLogged(first.entries.slice(before)),
		);

		expect(ownPresence()?.wanting).toEqual([
			expect.objectContaining({ said: WANTED }),
		]);
		expect(ownPresence()?.joined).toEqual(["#skynet"]);
		// Said only by a start that read them from its log.
		expect(
			again.sent.filter((one) => one.message.customType === SENSES_CARRIED),
		).toEqual([
			expect.objectContaining({
				message: expect.objectContaining({
					content: expect.stringContaining(WANTED),
				}),
			}),
		]);
	});

	it("is kept at each move, as the session holds it then", async () => {
		const env = noNode();
		const { entries, fire, tools } = await holding(env);
		const left = asLogged(entries);
		await fire("session_tree", {}, movedTo([]));
		await tools.get("mesh_join")?.execute("call-3", { group: "#osprey" });
		const before = entries.length;

		await fire("session_tree", {}, movedTo(left));

		const since = entries.slice(before);
		expect(keptOf(since, HEARD_KEPT), "the group joined since").toEqual([
			expect.objectContaining({ joined: ["#osprey", "#skynet"] }),
		]);
		expect(keptOf(since, SENSES_KEPT), "its senses stand there").toEqual([]);
	});

	// An entry naming no session is told and then written over; where it
	// couldn't be told it stays the newest, so the next start tells it.
	it("is not kept where the start kept none of it, as it couldn't be told", async () => {
		const env = noNode();
		const unnamed = unnamedOn(thisMachine(env));
		fixture.unsent = (message) =>
			message.customType === SENSES_CARRIED ||
			message.customType === HEARD_CARRIED;
		const { entries, fire } = await startSession(env, {}, unnamed);
		fixture.unsent = undefined;

		await fire("session_tree", {}, movedTo(unnamed));

		expect(keptOf(entries, SENSES_KEPT)).toEqual([]);
		expect(keptOf(entries, HEARD_KEPT)).toEqual([]);
	});

	it("is kept over an entry naming no session, once that one was told", async () => {
		const env = noNode();
		const unnamed = unnamedOn(thisMachine(env));
		const { entries, fire } = await startSession(env, {}, unnamed);
		const before = entries.length;

		await fire("session_tree", {}, movedTo(unnamed));

		const since = entries.slice(before);
		expect(keptOf(since, SENSES_KEPT)).toEqual([
			expect.objectContaining({ senses: [], session }),
		]);
		expect(keptOf(since, HEARD_KEPT)).toEqual([
			expect.objectContaining({ joined: [], session }),
		]);
	});
});
