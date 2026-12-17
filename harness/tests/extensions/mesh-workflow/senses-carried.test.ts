/**
 * A session carried to another machine takes up, from its log, the
 * senses it said where it was: said again in its presence here, told to
 * it once, and kept again as said here so no later start takes them up
 * twice. On the machine that kept them its presence stands, and where
 * no presence of it is left there, as after a kill that kept none, the
 * senses its log names as its own stand again.
 */
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SENSES_CARRIED } from "../../../extensions/mesh-workflow/peer/start-presence.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { type Sense, sensesIn } from "../../../lib/mesh/sense.ts";
import { SENSES_KEPT, sensesToKeep } from "../../../lib/mesh/senses-kept.ts";
import {
	fixture,
	noNode,
	ownPresence,
	type Sent,
	session,
	startSession,
} from "./support/mesh.ts";

/** A sense the session said on 9 December. */
const SAID: Sense = {
	id: "sense@2026-12-09T17:00:00.000Z",
	kind: "sense",
	since: "2026-12-09T17:00:00.000Z",
	said: "changes/git.example/jsama/tern/12 on=state",
};

/** The unit a sense this test's conversation says names. */
const WANTED = "changes/git.example/jsama/tern/14 on=state";

/** The log entry keeping `senses` as said on `machine`. */
const keptOn = (machine: string, senses: readonly Sense[] = [SAID]) => ({
	type: "custom",
	customType: SENSES_KEPT,
	data: sensesToKeep(senses, machine),
});

/** The log entry keeping `SAID` on `machine` as `by` said it. */
const keptBy = (machine: string, by: string) => ({
	type: "custom",
	customType: SENSES_KEPT,
	data: sensesToKeep([SAID], machine, by),
});

/** Another session, as the one a fork's log was copied from. */
const FORKED_FROM = "01a15f3a-2255-7463-9909-000000000000";

/** What the session kept of its senses, in order. */
const keptOf = (entries: readonly { type: string; data: unknown }[]) =>
	entries.filter((one) => one.type === SENSES_KEPT).map((one) => one.data);

/** Those kept, as a later start's log reads them. */
const asLogged = (entries: readonly { type: string; data: unknown }[]) =>
	keptOf(entries).map((data) => ({
		type: "custom",
		customType: SENSES_KEPT,
		data,
	}));

/** What the session was told of senses it was carried with. */
const toldOf = (sent: readonly Sent[]) =>
	sent.filter((one) => one.message.customType === SENSES_CARRIED);

/** A session whose conversation said a sense, so its presence holds it. */
async function sensing(env: NodeJS.ProcessEnv) {
	const started = await startSession(env);
	await started.tools
		.get("mesh_sense")
		?.execute("call-1", { action: "want", said: WANTED });
	return started;
}

describe("a session's senses, carried in its log", () => {
	it("stand again on the machine it was carried to, and it is told", async () => {
		const env = noNode();

		const { sent, entries } = await startSession(env, {}, [
			keptOn("elsewhere"),
		]);

		expect(ownPresence()?.wanting).toEqual([SAID]);
		expect(toldOf(sent)).toEqual([
			{
				message: expect.objectContaining({
					content: expect.stringContaining("carried here from elsewhere"),
				}),
				options: { deliverAs: "steer" },
			},
		]);
		expect(keptOf(entries), "kept again as said here").toEqual([
			expect.objectContaining({ senses: [SAID], machine: thisMachine(env) }),
		]);
	});

	it("are taken up once, a later start reading them as said here", async () => {
		const env = noNode();
		const carriedIn = [keptOn("elsewhere")];
		const first = await startSession(env, {}, carriedIn);

		const again = await startSession(env, {}, [
			...carriedIn,
			...asLogged(first.entries),
		]);

		expect(toldOf(again.sent)).toEqual([]);
		expect(keptOf(again.entries)).toEqual([]);
		expect(ownPresence()?.wanting).toEqual([SAID]);
	});

	it("are left to its presence on the machine that kept them", async () => {
		const env = noNode();
		await sensing(env);
		const held = ownPresence()?.wanting;

		const { sent, entries } = await startSession(env, {}, [
			keptBy(thisMachine(env), session),
		]);

		expect(ownPresence()?.wanting, "the presence stands").toEqual(held);
		expect(toldOf(sent)).toEqual([]);
		expect(keptOf(entries), "and the log is brought into line").toEqual([
			expect.objectContaining({ senses: held }),
		]);
	});

	// The first start on a harness that names its session, of a session
	// whose presence stands: its log is brought to name it, with no word.
	it("are left to its presence where the entry kept here names no session and holds the same", async () => {
		const env = noNode();
		await sensing(env);
		const held = sensesIn(ownPresence()?.wanting);

		const { sent, entries } = await startSession(env, {}, [
			keptOn(thisMachine(env), held),
		]);

		expect(ownPresence()?.wanting).toEqual(held);
		expect(toldOf(sent)).toEqual([]);
		expect(keptOf(entries)).toEqual([
			expect.objectContaining({ senses: held, session }),
		]);
	});

	it("are named where the entry kept here names no session and its presence holds others", async () => {
		const env = noNode();
		await sensing(env);
		const held = ownPresence()?.wanting;

		const { sent } = await startSession(env, {}, [keptOn(thisMachine(env))]);

		expect(ownPresence()?.wanting, "the presence stands").toEqual(held);
		expect(toldOf(sent)).toEqual([
			expect.objectContaining({
				message: expect.objectContaining({
					content: expect.stringContaining(`:\n${SAID.id}: ${SAID.said}\n`),
				}),
			}),
		]);
	});

	// A kill that lets no shutdown run keeps no presence in the log, and
	// a presence kept is taken once: the log's senses are the only copy.
	it("stand again on the machine that kept them, where no presence of it is left there", async () => {
		const env = noNode();

		const { sent, entries } = await startSession(env, {}, [
			keptBy(thisMachine(env), session),
		]);

		expect(ownPresence()?.wanting).toEqual([SAID]);
		expect(toldOf(sent)).toEqual([
			{
				message: expect.objectContaining({
					content: expect.stringContaining(
						"presence on this machine was gone when it started",
					),
				}),
				options: { deliverAs: "steer" },
			},
		]);
		expect(keptOf(entries), "its log keeps them already").toEqual([]);
	});

	it("are not told again at a later start, whose presence stands", async () => {
		const env = noNode();
		const kept = [keptBy(thisMachine(env), session)];
		await startSession(env, {}, kept);

		const again = await startSession(env, {}, kept);

		expect(toldOf(again.sent)).toEqual([]);
		expect(ownPresence()?.wanting).toEqual([SAID]);
	});

	// A hosted conversation's presence goes with it at each close, and a
	// node removes one with its connection, so each such opening reads
	// the log again: what it holds is laid once, never beside itself.
	it("stand once each, and are told once, at every opening that finds no presence", async () => {
		const env = noNode();
		const kept = [keptBy(thisMachine(env), session)];
		const first = await startSession(env, {}, kept);
		await first.tools
			.get("mesh_sense")
			?.execute("call-1", { action: "want", said: WANTED });
		createPresences(join(fixture.paths.mesh, "presence")).forget(session);

		const again = await startSession(env, {}, [
			...kept,
			...asLogged(first.entries),
		]);

		expect(ownPresence()?.wanting, "each once").toEqual([
			SAID,
			expect.objectContaining({ said: WANTED }),
		]);
		expect(toldOf(first.sent)).toHaveLength(1);
		expect(toldOf(again.sent)).toEqual([
			expect.objectContaining({
				message: expect.objectContaining({
					content: expect.stringContaining(
						`the 2 senses it had said stand again in its presence on this machine:\n${SAID.id}: ${SAID.said}\n`,
					),
				}),
			}),
		]);
		expect(keptOf(again.entries), "its log keeps them already").toEqual([]);
	});

	// Every entry kept before entries named their session, which a
	// fork's log holds as its parent's does.
	it("are named and not taken up where the entry kept here names no session", async () => {
		const env = noNode();
		const unnamed = [keptOn(thisMachine(env))];

		const first = await startSession(env, {}, unnamed);

		expect(ownPresence()?.wanting).toBeUndefined();
		expect(toldOf(first.sent)).toEqual([
			{
				message: expect.objectContaining({
					content: expect.stringContaining(
						`none was taken up: a session forked from another starts with that one's log, and they may be that one's. Its log holds 1 sense that doesn't stand in its presence:\n${SAID.id}: ${SAID.said}\n`,
					),
				}),
				options: { deliverAs: "steer" },
			},
		]);
		expect(
			keptOf(first.entries),
			"kept as its own, so it is told once",
		).toEqual([expect.objectContaining({ senses: [], session })]);

		const again = await startSession(env, {}, [
			...unnamed,
			...asLogged(first.entries),
		]);

		expect(toldOf(again.sent)).toEqual([]);
	});

	// An empty entry naming it, written over the old one untold, would
	// have no later start say which senses it had.
	it("have no entry of its own written over one naming no session until it was told, and are told at its next start", async () => {
		const env = noNode();
		const unnamed = [keptOn(thisMachine(env))];
		fixture.unsent = (message) => message.customType === SENSES_CARRIED;
		const first = await startSession(env, {}, unnamed);
		expect(keptOf(first.entries), "kept before it was told").toEqual([]);
		fixture.unsent = undefined;

		const again = await startSession(env, {}, [
			...unnamed,
			...asLogged(first.entries),
		]);

		expect(
			toldOf(again.sent),
			"though the first start's presence stands",
		).toEqual([
			expect.objectContaining({
				message: expect.objectContaining({
					content: expect.stringContaining(`${SAID.id}: ${SAID.said}`),
				}),
			}),
		]);
		expect(keptOf(again.entries), "kept once told").toEqual([
			expect.objectContaining({ senses: [], session }),
		]);
	});

	// What it took up stands in its presence whether or not it could be
	// told, so the log says so at once and no later start takes it twice.
	it("stand and are kept as said here where it took them up and couldn't be told", async () => {
		const env = noNode();
		fixture.unsent = (message) => message.customType === SENSES_CARRIED;

		const { sent, entries } = await startSession(env, {}, [
			keptOn("elsewhere"),
		]);

		expect(toldOf(sent)).toEqual([]);
		expect(ownPresence()?.wanting).toEqual([SAID]);
		expect(keptOf(entries)).toEqual([
			expect.objectContaining({ senses: [SAID], machine: thisMachine(env) }),
		]);
	});

	// pi forks a session by copying its log under a new id, and the fork
	// runs beside the session it was made from.
	it("are none of a fork's, whose log holds those of the session it was made from", async () => {
		const env = noNode();

		const { sent, entries } = await startSession(env, {}, [
			keptBy(thisMachine(env), FORKED_FROM),
		]);

		expect(ownPresence()?.wanting).toBeUndefined();
		expect(toldOf(sent)).toEqual([]);
		expect(
			keptOf(entries),
			"and it keeps its own from its first start",
		).toEqual([expect.objectContaining({ senses: [], session })]);
	});

	it("are none where it lowered its last elsewhere, an older presence here notwithstanding", async () => {
		const env = noNode();
		await sensing(env);

		const { sent } = await startSession(env, {}, [keptOn("elsewhere", [])]);

		expect(ownPresence()?.wanting).toBeUndefined();
		expect(toldOf(sent)).toEqual([]);
	});

	it("are kept at a start that holds some its log never kept", async () => {
		const env = noNode();
		await sensing(env);

		const { entries } = await startSession(env);

		expect(keptOf(entries)).toEqual([
			expect.objectContaining({
				senses: [expect.objectContaining({ said: WANTED })],
			}),
		]);
	});

	it("are kept as the conversation says one", async () => {
		const env = noNode();

		const { entries } = await sensing(env);

		expect(keptOf(entries)).toEqual([
			expect.objectContaining({
				senses: [expect.objectContaining({ said: WANTED })],
				machine: thisMachine(env),
			}),
		]);
	});
});
