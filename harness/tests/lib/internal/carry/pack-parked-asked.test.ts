/**
 * What pi-carry's two words for a parked session's pack ask of this
 * machine's sessions (pack-parked-asked.ts): the named session goes
 * as one no pi runs and nothing holds parked, and any other whose
 * process is counted in another pid namespace, which a run in a
 * fence can't ask after, counts as run; and the named session is
 * never one a pi may run unseen. That such a session is said
 * by the pack is the fence's to show
 * (pack-parked-fenced.process.test.ts).
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { parkedAsked } from "../../../../lib/internal/carry/pack-parked-asked.ts";
import { currentProcessIdentity } from "../../../../lib/internal/quest/sessions/process-liveness.ts";
import type { SessionRecord } from "../../../../lib/internal/quest/sessions/session-registry.ts";
import {
	markParked,
	parkFolder,
} from "../../../../lib/internal/session/park-marker.ts";

const QUEST = "QEST-20261218-ASKEDP";
const NAMED = "01a19111-pi-parked";
const OTHER = "01a19111-pi-other";

const made: string[] = [];
afterEach(() => {
	vi.unstubAllEnvs();
	for (const folder of made.splice(0)) rmSync(folder, { recursive: true });
});

const refuse = (why: string): never => {
	throw new Error(why);
};

/** A session's record, naming a process counted in `pidSpace` where one is given. */
const recordOf = (sessionId: string, pidSpace?: string): SessionRecord => ({
	sessionId,
	instanceId: `i-${sessionId}`,
	cwd: "/home/joel/src/app",
	quest: QUEST,
	openedAt: "2026-12-18T10:00:00.000Z",
	...(pidSpace === undefined
		? {}
		: {
				process: {
					hostId: "elsewhere-host",
					pid: 2,
					startToken: "never",
					pidSpace,
				},
			}),
});

/** The pack of {@link NAMED}, asked with its hypha's work. */
const packOf = () =>
	parkedAsked([QUEST], { parked: true, hypha: true, session: NAMED }, refuse);

/** Marks `session` parked in this machine's park folder, a test's own. */
function parkedHere(session: string): void {
	const state = mkdtempSync(join(tmpdir(), "pack-asked-"));
	made.push(state);
	vi.stubEnv("XDG_STATE_HOME", state);
	markParked(
		{
			session,
			sessionFile: join(state, `${session}.jsonl`),
			cwd: state,
			addresses: ["ASKED1"],
			quest: QUEST,
			parkedAt: "2026-12-18T14:40:00.000Z",
			pid: 2,
			wake: "",
		},
		parkFolder(),
	);
}

describe("whether a pi runs a session, asked by a parked session's pack", () => {
	it("counts another session whose process is counted in another pid namespace as run", () => {
		const asked = packOf();

		expect(
			asked.runs(recordOf(OTHER, "pid:[1]")),
			"a pi this run can't ask after may run it",
		).toBe(true);
	});

	it("asks this machine's processes after another session whose record names none", () => {
		const asked = packOf();

		expect(
			asked.runs(recordOf(OTHER)),
			"no process is named, so none runs it",
		).toBe(false);
	});

	// A holder may keep a parked session's pi standing, stopped: its
	// record's process is then this very one, alive.
	it("never asks after the named session, though the process its record names stands", () => {
		const asked = packOf();
		const standing = {
			...recordOf(NAMED),
			process: currentProcessIdentity(),
		};

		expect(
			asked.runs(standing),
			"it is parked by its marker, whatever process stands",
		).toBe(false);
		expect(
			parkedAsked([QUEST], {}, refuse).runs(standing),
			"where a carry of the rest would find that process running",
		).toBe(true);
	});

	it("counts no session as run for its pid namespace where no pack was asked", () => {
		const asked = parkedAsked([QUEST], {}, refuse);

		expect(
			asked.runs(recordOf(OTHER, "pid:[1]")),
			"a carry of the rest asks this machine's processes, as it always has",
		).toBe(false);
	});
});

describe("whether a pi may run a session unseen, asked by a parked session's pack", () => {
	// A pack runs in a fence, which sees no process of the room above
	// it: left to that, the session it was asked to pack would stay.
	const unseenByThisMachine = () => true;
	const packing = () =>
		parkedAsked(
			[QUEST],
			{ parked: true, session: NAMED },
			refuse,
			unseenByThisMachine,
		);

	it("never says so of the named session, which its marker says is parked", () => {
		expect(
			packing().mayRunApart(recordOf(NAMED, "pid:[1]")),
			"the session being packed",
		).toBe(false);
	});

	it("says so of another this machine can't see, and of any where no pack was asked", () => {
		const rest = parkedAsked([QUEST], {}, refuse, unseenByThisMachine);

		expect(
			packing().mayRunApart(recordOf(OTHER, "pid:[1]")),
			"a session beside the one being packed",
		).toBe(true);
		expect(
			rest.mayRunApart(recordOf(NAMED, "pid:[1]")),
			"a carry of the rest names no session",
		).toBe(true);
	});
});

describe("whether a session is held parked, asked by a parked session's pack", () => {
	it("says the named session isn't, though its marker stands, so it goes as one that rests", () => {
		parkedHere(NAMED);

		expect(packOf().held(NAMED), "the session being packed").toBe(false);
	});

	it("says any other is, where its marker stands", () => {
		parkedHere(OTHER);

		expect(packOf().held(OTHER), "a session parked beside it").toBe(true);
	});
});
