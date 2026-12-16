/**
 * A session whose leaf moves in its tree, behind the entry its log
 * last kept its senses or its groups in, keeps them again on the
 * branch it moved to. A start reads only the branch it is handed, so
 * one after such a move would otherwise read what the session held
 * before it said the sense or joined the group, or nothing at all.
 */
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { HEARD_KEPT } from "../../../lib/mesh/heard-kept.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { SENSES_KEPT } from "../../../lib/mesh/senses-kept.ts";
import {
	fixture,
	noNode,
	ownPresence,
	session,
	startSession,
} from "./support/mesh.ts";

/** The unit a sense this test's conversation says names. */
const WANTED = "changes/git.example/jsama/tern/14 on=state";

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

	it("is written once where the branch moved to keeps it already", async () => {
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

		await startSession(env, {}, asLogged(first.entries.slice(before)));

		expect(ownPresence()?.wanting).toEqual([
			expect.objectContaining({ said: WANTED }),
		]);
		expect(ownPresence()?.joined).toEqual(["#skynet"]);
	});

	it("is kept on the branch moved to and never again on the one left", async () => {
		const env = noNode();
		const { entries, fire, tools } = await holding(env);
		await fire("session_tree", {}, movedTo([]));
		const before = entries.length;

		await tools.get("mesh_join")?.execute("call-3", { group: "#osprey" });

		expect(keptOf(entries.slice(before), HEARD_KEPT)).toEqual([
			expect.objectContaining({ joined: ["#osprey", "#skynet"] }),
		]);
		expect(keptOf(entries.slice(before), SENSES_KEPT)).toEqual([]);
	});
});
