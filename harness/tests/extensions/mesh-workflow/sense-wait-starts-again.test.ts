/**
 * A wait for word through a plain pi's start again on the log it runs
 * on. The quit ends the pi's presence, so its node takes each of its
 * senses anew as the pi that starts says them: a record at a new
 * count, told how its unit stands with nothing marked as changed.
 * Read against the marks the wait kept of its node's records, that is
 * no word, and a change made between the quit and the start would
 * never be told; read against nothing, it is word at every start, a
 * turn for each sense as their first readings come apart. So the quit
 * writes in the log what each unit held as the wait last read it, and
 * the pi opened on the log waits on under the job's id, told how a
 * sense stands only where it holds something else. A room's seat's
 * start is the same. A later start on the same log takes nothing up
 * again.
 */

import { EventEmitter } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import jobWorkflow from "../../../extensions/job-workflow/index.ts";
import { CARRIED_ENTRY } from "../../../extensions/job-workflow/moved.ts";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import {
	type Sensing,
	sense,
	takeUpWait,
} from "../../../extensions/mesh-workflow/tools/sense.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { startsAgainOn } from "../../../lib/internal/session/restart-carries.ts";
import { findJobHost } from "../../../lib/jobs/index.ts";
import { takesUpCarried } from "../../../lib/jobs/take-up.ts";
import { SENSE_WAIT_WORK } from "../../../lib/mesh/sense.ts";
import type { TrayAnswer } from "../../../lib/mesh/sensed.ts";
import { until } from "../../support/until.ts";
import {
	type Answers,
	cell,
	FIRST,
	holding,
	QUIET,
	record,
	UNIT,
	useCells,
} from "./support/sense.ts";

useCells();

const SESSION = "s1";
let folder: string;
/** The log the session runs on: one a case, so no mark outlives it. */
const file = () => join(folder, "session.jsonl");

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "wait-starts-again-"));
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

/** A pi on the job workflow, opened on `log`, keeping what it says. */
function open(log: unknown[]) {
	const handlers = new Map<string, ((e: unknown, c: unknown) => unknown)[]>();
	const events = createEventBus();
	const said: string[] = [];
	const pi = {
		events,
		on: (name: string, handler: (e: unknown, c: unknown) => unknown) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		registerCommand: () => {},
		registerTool: () => {},
		sendUserMessage: (text: string) => said.push(text),
		appendEntry: (customType: string, data: unknown) =>
			log.push({ type: "custom", customType, data }),
	};
	const ctx = {
		hasUI: true,
		isIdle: () => true,
		sessionManager: {
			getBranch: () => log,
			getSessionId: () => SESSION,
			getSessionFile: () => file(),
		},
		ui: {
			setStatus: () => {},
			theme: { fg: (_colour: string, text: string) => text },
			notify: () => {},
		},
	};
	jobWorkflow(pi as unknown as ExtensionAPI, { signals: new EventEmitter() });
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? [])
			await withSession(SESSION, () => handler(event, ctx));
	};
	/** The jobs out, as the job list names them. */
	const out = () =>
		(findJobHost(events)?.running?.() ?? []).map(
			(job) => `${job.id}: ${job.label}`,
		);
	return { events, said, fire, out };
}

/** What a log's carried entries name: each job's id and the work written. */
const carriedIn = (log: unknown[]) =>
	log
		.filter(
			(entry): entry is { data: { jobs: { id: string; work: unknown }[] } } =>
				typeof entry === "object" &&
				entry !== null &&
				"customType" in entry &&
				entry.customType === CARRIED_ENTRY,
		)
		.flatMap((entry) => entry.data.jobs);

/** How the unit stands, as a node tells a sense it took: nothing named as changed. */
const stands = (seq: number, checks = "passing") =>
	record({
		seq,
		told: [
			{
				unit: UNIT,
				at: "2026-12-04T23:39:00Z",
				changed: [],
				fields: { checks: [checks] },
			},
		],
	});

/** A tray's answer that comes when the test says: its node took the sense anew. */
function later() {
	let taken: (answer: TrayAnswer) => void = () => {};
	const anew = new Promise<TrayAnswer>((resolve) => {
		taken = resolve;
	});
	return { anew, taken: (answer: TrayAnswer) => taken(answer) };
}

/** Takes back the mark a case's quit was armed by. */
let unarm = () => {};

afterEach(() => unarm());

/**
 * A pi with a sense said, read as it stood at the seventh record, and
 * a wait for word of it out, which then quit to start again on its
 * log: armed by its park watch where `plain`, as a seat's is where
 * not. Answers the log it left and the wait's job.
 */
async function quitToStartAgain(plain = true) {
	const log: unknown[] = [];
	const pi = open(log);
	await pi.fire("session_start", { reason: "startup" });
	const before = cell({
		read: holding(stands(7)),
		waits: [new Promise(() => {})],
	});
	const sensing: Sensing = {
		...before.sensing,
		hold: (label, carry) =>
			findJobHost(pi.events)?.start({ kind: "sense", label, carry }),
	};
	const at = { peer: before.peer } as unknown as Local;
	await sense(at, { action: "want", said: UNIT }, sensing);
	await sense(at, { action: "read" }, sensing);
	await sense(at, { action: "wait" }, sensing);
	await before.settled();
	const [job] = pi.out();

	unarm = startsAgainOn(file(), plain);
	await pi.fire("session_shutdown", { reason: "quit" });
	await before.settled();

	return { log, job, cellOf: before.peer.signature, saidBefore: pi.said };
}

/** The pi opened on `log`, its node's tray answering `answers`. */
async function startedOn(log: unknown[], answers: Answers) {
	const pi = open(log);
	const after = cell(answers);
	takesUpCarried(pi.events, SENSE_WAIT_WORK, (work) =>
		takeUpWait(work, after.sensing),
	);
	await pi.fire("session_start", { reason: "startup" });
	await after.settled();
	return { ...pi, waited: after.waited };
}

describe("a wait for word, through its plain pi's start again on its own log", () => {
	it("is written in the log with what each unit held and no mark of its node's records, and nothing is said of it", async () => {
		const { log, job, cellOf, saidBefore } = await quitToStartAgain();

		expect(job).toBe("j1: word of 1 sense");
		const [carried] = carriedIn(log);
		expect(carried).toEqual(
			expect.objectContaining({
				id: "j1",
				work: expect.objectContaining({
					kind: SENSE_WAIT_WORK,
					still: true,
					cell: cellOf,
					own: [FIRST],
				}),
			}),
		);
		expect(
			carried?.work,
			"no mark of the records its node had",
		).not.toHaveProperty("seen");
		expect(carried?.work, "what its unit held, as a digest").toEqual(
			expect.objectContaining({
				stood: { [FIRST]: { [UNIT]: expect.stringMatching(/^[0-9a-f]+$/u) } },
			}),
		);
		expect(JSON.stringify(carried?.work)).not.toContain("passing");
		expect(saidBefore, "the quit says no end of the wait").toEqual([]);
	});

	it("is taken up by no later start on the same log", async () => {
		const { log } = await quitToStartAgain();
		const next = await startedOn(log, { read: holding(stands(9, "failing")) });
		await until("the word is said", () => next.said.length > 0);

		const third = await startedOn(log, { read: holding(stands(9)) });

		expect(third.out(), "no wait laid twice").toEqual([]);
		expect(third.said, "no word told twice").toEqual([]);
	});
});

// A plain pi's quit ends its presence and a seat's node takes its
// presence away as its link closes, so either's node takes each sense
// anew once the pi that started says it.
describe.each([
	["its plain pi's start again on its own log", true],
	["a room's seat's start again", false],
])("a wait for word, through %s", (_how, plain) => {
	// The node took the sense anew before the pi that started read: a
	// record it never read, at a new count, naming nothing as changed.
	it("says nothing of a sense its node took anew that holds what the wait had read", async () => {
		const { log } = await quitToStartAgain(plain);

		const next = await startedOn(log, {
			read: holding(stands(9)),
			waits: [new Promise(() => {})],
		});

		expect(next.said, "no turn for a start").toEqual([]);
		expect(next.out(), "it waits on").toEqual(["j1: word of 1 sense"]);
		expect(next.waited(), "asked past the record taken anew").toEqual([
			["wait", 3600, 9],
		]);
	});

	// The pi that started read before its node took the sense again,
	// as it does where two senses' first readings come apart.
	it("waits on through a sense taken anew after its first read, holding what the wait had read", async () => {
		const { log } = await quitToStartAgain(plain);
		const first = later();

		const next = await startedOn(log, {
			read: QUIET,
			waits: [first.anew, new Promise(() => {})],
		});
		first.taken(holding(stands(9)));
		await until("it waits again", () => next.waited().length > 1);

		expect(next.said, "no turn for a start").toEqual([]);
		expect(next.out()).toEqual(["j1: word of 1 sense"]);
	});

	// Whatever moved between the quit and the start is in how it stands.
	it("is told once how a sense its node took anew stands, where it holds something else", async () => {
		const { log } = await quitToStartAgain(plain);

		const next = await startedOn(log, {
			read: holding(stands(9, "failing")),
		});
		await until("the word is said", () => next.said.length > 0);

		expect(next.said.length, "said once").toBe(1);
		expect(next.said[0]).toContain("j1");
		expect(next.said[0]).toContain("Word of 1 sense");
		expect(next.said[0]).toContain("checks=failing");
		expect(next.out(), "its job ended with its word").toEqual([]);
	});

	it("is told once of a move made after its first read, as the one job it was", async () => {
		const { log } = await quitToStartAgain(plain);
		const first = later();

		const next = await startedOn(log, { read: QUIET, waits: [first.anew] });

		expect(next.out()).toEqual(["j1: word of 1 sense"]);
		expect(next.said, "nothing to say yet").toEqual([]);

		first.taken(holding(stands(9, "failing")));
		await until("the word is said", () => next.said.length > 0);

		expect(next.said.length, "said once").toBe(1);
		expect(next.said[0]).toContain("checks=failing");
	});
});

describe("a wait for word, through a room's seat's start again", () => {
	it("is written in the log with its marks of its node's records, as before, and what each unit held", async () => {
		const { log } = await quitToStartAgain(false);

		expect(carriedIn(log)[0]?.work).toEqual(
			expect.objectContaining({
				seen: { [FIRST]: "7/taken/1/0/2026-12-04T23:39:00Z" },
				stood: { [FIRST]: { [UNIT]: expect.stringMatching(/^[0-9a-f]+$/u) } },
			}),
		);
	});
});
