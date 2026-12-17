/**
 * A wait for word through a plain pi's start again on the log it runs
 * on: the quit writes the wait in the log with what it had read and
 * says nothing of it, and the pi opened on the log waits on under the
 * job's id from there. So word that came between the two is told once,
 * a wait with no word yet stands on as one job, and a later start on
 * the same log takes nothing up again.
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
import { until } from "../../support/until.ts";
import {
	type Answers,
	cell,
	FIRST,
	holding,
	record,
	taken,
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

/**
 * A pi with a sense said and a wait for word of it out, its tray read
 * as far as the seventh record, which then quit to start again on its
 * log. Answers the log it left and the wait's job.
 */
async function quitToStartAgain() {
	const log: unknown[] = [];
	const pi = open(log);
	await pi.fire("session_start", { reason: "startup" });
	const before = cell({
		read: holding(taken(7)),
		waits: [new Promise(() => {})],
	});
	const sensing: Sensing = {
		...before.sensing,
		hold: (label, carry) =>
			findJobHost(pi.events)?.start({ kind: "sense", label, carry }),
	};
	const at = { peer: before.peer } as unknown as Local;
	await sense(at, { action: "want", said: UNIT }, sensing);
	await sense(at, { action: "wait" }, sensing);
	await before.settled();
	const [job] = pi.out();

	startsAgainOn(file());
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

describe("a wait for word, through its pi's start again on its own log", () => {
	it("is written in the log with what it had read, and nothing is said of it", async () => {
		const { log, job, cellOf, saidBefore } = await quitToStartAgain();

		expect(job).toBe("j1: word of 1 sense");
		expect(carriedIn(log)).toEqual([
			expect.objectContaining({
				id: "j1",
				work: expect.objectContaining({
					kind: SENSE_WAIT_WORK,
					still: true,
					cell: cellOf,
					seen: { [FIRST]: "7/taken/0/0/" },
					own: [FIRST],
				}),
			}),
		]);
		expect(saidBefore, "the quit says no end of the wait").toEqual([]);
	});

	it("tells once, after the start, the word that came between", async () => {
		const { log } = await quitToStartAgain();

		const next = await startedOn(log, { read: holding(record({ seq: 8 })) });
		await until("the word is said", () => next.said.length > 0);

		expect(next.said.length, "said once").toBe(1);
		expect(next.said[0]).toContain("j1");
		expect(next.said[0]).toContain("Word of 1 sense");
		expect(next.said[0]).toContain("checks=passing");
		expect(next.out(), "its job ended with its word").toEqual([]);
	});

	it("stands on as the one job it was, asked past what it had read, where no word came", async () => {
		const { log } = await quitToStartAgain();

		const next = await startedOn(log, {
			read: holding(taken(7)),
			waits: [new Promise(() => {})],
		});

		expect(next.out()).toEqual(["j1: word of 1 sense"]);
		expect(next.waited().map(([, , after]) => after)).toEqual([7]);
		expect(next.said, "nothing to say yet").toEqual([]);
	});

	it("is taken up by no later start on the same log", async () => {
		const { log } = await quitToStartAgain();
		const next = await startedOn(log, { read: holding(record({ seq: 8 })) });
		await until("the word is said", () => next.said.length > 0);

		const third = await startedOn(log, { read: holding(record({ seq: 8 })) });

		expect(third.out(), "no wait laid twice").toEqual([]);
		expect(third.said, "no word told twice").toEqual([]);
	});
});
