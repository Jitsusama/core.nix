/**
 * A session at rest its node moves says so as it packs, through a
 * whole session: whether its order saw it at rest reaches its carry
 * only through what its state hands the ordering (peer/state.ts,
 * peer/order-stands.ts), and what it lays is read from its own mesh
 * state (peer/leaves-at-rest.ts). With either hand-over dropped every
 * part still passes on its own, and the session lands awake, which
 * nothing else would say.
 */

import {
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { sessionRegistryDir } from "../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { letIn } from "../../../lib/internal/session/turned-away.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { PRESENCE_KEPT } from "../../../lib/mesh/worker-presences.ts";
import { until } from "../../support/until.ts";
import { fixture, session, startSession } from "./support/mesh.ts";

const QUEST = "QEST-20261218-R3STED";

/** What a room that lands a session parked says its arrival takes. */
const LANDS_PARKED = JSON.stringify({
	takes: 1,
	sharedTrees: false,
	landsParked: true,
});

const loaded = () => join(sessionRegistryDir(), `${session}.json`);

/** The done file a carry of the session from here leaves. */
const doneFile = () =>
	join(
		questWorkspacesRoot(),
		QUEST,
		"handover",
		thisMachine(),
		`${session}.done.json`,
	);

afterEach(() => {
	closeLanded(session);
	letIn(session);
	rmSync(loaded(), { force: true });
	rmSync(join(questWorkspacesRoot(), QUEST), { recursive: true, force: true });
});

/**
 * The session started idle with a hypha loaded, whose close does
 * nothing, and what carries it to skiff by an order steered into its
 * inbox as `by` wrote it, answering what its done file then says.
 */
async function restingSession() {
	mkdirSync(sessionRegistryDir(), { recursive: true });
	writeFileSync(
		loaded(),
		JSON.stringify({
			sessionId: session,
			instanceId: "i-1",
			cwd: fixture.root,
			quest: QUEST,
			openedAt: "2026-12-18T07:00:00.000Z",
		}),
	);
	const steer = join(fixture.root, "steer");
	fixture.paths = { ...fixture.paths, steer };
	const told: string[] = [];
	// Every other call a screen takes is answered with nothing.
	const ui = new Proxy(
		{},
		{
			get: (_, key) =>
				key === "notify" ? (text: string) => told.push(text) : () => undefined,
		},
	);
	const { entries } = await startSession(
		{},
		{
			hasUI: true,
			ui,
			isIdle: () => true,
			hasPendingMessages: () => false,
			abort: () => undefined,
			// Plain pi's close, which never lands here.
			shutdown: () => {},
		},
	);
	const carriedBy = async (by: string): Promise<Record<string, unknown>> => {
		const inbox = inboxOf(steer, "7M6JKG");
		mkdirSync(inbox, { recursive: true });
		const name = join(inbox, `${Date.now()}-0a1b.json`);
		writeFileSync(
			`${name}.tmp`,
			JSON.stringify({
				act: "ordered-carry",
				to: "skiff",
				why: "this machine is being emptied",
				by,
				from: by,
				takes: LANDS_PARKED,
			}),
		);
		renameSync(`${name}.tmp`, name);
		await until(
			"its carry to skiff",
			() => told.some((text) => /^Carried to skiff[;,]/.test(text)),
			10_000,
		).catch((error: unknown) => {
			throw new Error(
				`${error instanceof Error ? error.message : String(error)} Told: ${JSON.stringify(told)}`,
			);
		});
		return JSON.parse(readFileSync(doneFile(), "utf8"));
	};
	/** The presences it kept in its log, as it appended them. */
	const kept = () =>
		entries
			.filter((entry) => entry.type === PRESENCE_KEPT)
			.map((entry) => entry.data as Record<string, unknown>);
	return { carriedBy, kept };
}

// Each case is given 30 s, so one that hangs says so soon: a session
// first looks at its inbox three seconds after it starts, as it does
// for a person, and its carry may take its ten.
describe("a session at rest, carried by an order steered into its inbox", () => {
	it("says it lands parked where its node chose the carry, and keeps its presence for the landing", async () => {
		const one = await restingSession();

		const said = await one.carriedBy(`node@${thisMachine()}`);

		expect(said.landsParked, "the word a landing reads").toBe(true);
		const parked = said.parked as { addresses: string[]; parkedAt: string };
		expect(parked.addresses, "the addresses it answers to").toContain("7M6JKG");
		const kept = one.kept();
		expect(kept, "one presence kept in its log").toHaveLength(1);
		expect(kept[0]?.machine, "named for the machine it left").toBe(
			thisMachine(),
		);
		expect(kept[0]?.leftFor, "and where it went").toBe("skiff");
		expect(kept[0]?.at, "dated as its done file says it parked").toBe(
			parked.parkedAt,
		);
	}, 30_000);

	it("says nothing where the session asked the carry of itself", async () => {
		const one = await restingSession();

		const said = await one.carriedBy("7M6JKG");

		expect(Object.keys(said), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(one.kept(), "no presence kept for a landing").toEqual([]);
	}, 30_000);
});
