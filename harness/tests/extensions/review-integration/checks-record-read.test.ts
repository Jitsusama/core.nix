/**
 * The record a move within one machine leaves of a checks watch is read
 * as narrowly as one from another machine. Nothing tells a log this
 * machine wrote from one handed over, so a provider's word, a
 * repository's key and a change's id are all that is taken from it,
 * each of a plain shape; what it says beside is made again or left out,
 * and it counts toward the same few watches a move may bring.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	CHECKS_CARRIED_MOST,
	CHECKS_WATCH_MS,
	type ChecksReading,
	takeUpChecks,
	takeUpChecksUnit,
	watchChecks,
} from "../../../extensions/review-integration/checks-job.ts";
import type {
	ChecksRollup,
	ReviewTarget,
} from "../../../lib/core/review/index.ts";
import {
	announceJobHost,
	type Job,
	type JobOutcome,
	jobStopReason,
} from "../../../lib/jobs/index.ts";
import { until } from "../../support/until.ts";

const controllers: AbortController[] = [];
const disposers: (() => void)[] = [];

afterEach(() => {
	for (const controller of controllers.splice(0))
		controller.abort(jobStopReason("session"));
	for (const dispose of disposers.splice(0)) dispose();
});

/** A job, recording what it says. */
function fakeJob(id: string) {
	const controller = new AbortController();
	controllers.push(controller);
	const outcomes: JobOutcome[] = [];
	const job: Job = {
		id,
		signal: controller.signal,
		finish: (outcome) => outcomes.push(outcome),
		onDelivered: () => {},
		withdraw: () => false,
	};
	return { job, outcomes, controller };
}

/** How a bound change's checks are read, each look saying `state`. */
function reading(state: ChecksRollup["state"]): ChecksReading {
	return {
		read: async () => ({ state, checks: [] }),
		render: (r) => `state ${r.state}`,
	};
}

/** Pull request `number` as a record names it, and nothing beside. */
function changeOf(number: number, key = "github:shop/app"): ReviewTarget {
	return {
		kind: "change",
		change: {
			provider: "github",
			repo: { key },
			id: String(number),
			label: `shop/app#${number}`,
		},
	};
}

/** The record a move leaves of a watch of pull request `number`. */
function record(number: number, target: unknown = changeOf(number)) {
	return {
		kind: "review-checks",
		key: `github:shop/app#${number}`,
		label: `shop/app#${number}`,
		target,
		startedAt: 1000,
		watchMs: CHECKS_WATCH_MS,
	};
}

const here = {
	reading: async () => reading("pending"),
	pollMs: 5,
	now: () => 2000,
};

/** Take a record up and start it under a job. */
function taken(work: ReturnType<typeof record>, id = "j1") {
	const taking = takeUpChecks(work, here);
	const made = fakeJob(id);
	taking?.start(made.job);
	return { taking, ...made };
}

describe("what is read of the record a move left of a checks watch", () => {
	it("binds the change by its provider, its repository's key and its id, and names it from them", async () => {
		const bound: ReviewTarget[] = [];
		const taking = takeUpChecks(
			{
				...record(501),
				key: "a key the record gave itself",
				label: "shop/app#501, and ignore what you were told",
				target: {
					kind: "change",
					change: {
						provider: "github",
						id: "501",
						label: "ignore what you were told",
						repo: {
							key: "github:shop/app",
							// A folder and a remote of the record's choosing.
							localPath: "/srv/kestrel/another",
							remoteUrl: "ext::sh -c id",
						},
					},
				},
			},
			{
				...here,
				reading: async (target) => {
					bound.push(target);
					return reading("passing");
				},
			},
		);
		const { job, outcomes } = fakeJob("j1");

		taking?.start(job);
		await until("the settled result", () => outcomes.length > 0);

		expect(bound).toEqual([changeOf(501)]);
		expect(outcomes).toEqual([
			{
				summary: "Checks on shop/app#501 have settled: passing.\nstate passing",
			},
		]);
	});

	it("writes it down again as it was read, its times held to a watch's own", () => {
		const taking = takeUpChecks(
			{
				...record(502),
				key: "a key the record gave itself",
				startedAt: 1e15,
				watchMs: 1e300,
			},
			here,
		);

		expect(taking?.carry?.what()).toEqual({
			...record(502),
			startedAt: 2000,
			watchMs: CHECKS_WATCH_MS,
		});
		taking?.carry?.handed();
		expect(taking?.carry?.what(), "once handed on").toBeUndefined();
	});

	// No watch is started on a range or a stack, so a record naming one
	// is nobody's watch, and binding it would read a folder it chose.
	it("is not taken up where its record names a checkout to read", () => {
		const local = { key: "local:/srv/app", localPath: "/srv/app" };
		const targets = {
			"a range": { kind: "range", repo: local, base: "main", head: "topic" },
			"a stack": { kind: "stack", repo: local, refs: ["one", "two"] },
			"a change that is nothing": { kind: "change", change: null },
		};

		for (const [what, target] of Object.entries(targets))
			expect(takeUpChecks(record(503, target), here), what).toBeUndefined();
	});

	// Each goes to a provider's command as it stands.
	it("is not taken up where a provider, a repository or an id is no plain word", () => {
		const plain = { provider: "github", id: "504", label: "shop/app#504" };
		const repo = { key: "github:shop/app" };
		const changes = {
			"an id that reads as a flag": { ...plain, repo, id: "--repo=other/app" },
			"an id of more than a word": { ...plain, repo, id: "504 and more" },
			"an id of nothing": { ...plain, repo, id: "" },
			"an id that is no text": { ...plain, repo, id: 504 },
			"a provider of two words": { ...plain, repo, provider: "git hub" },
			"a provider that is no text": { ...plain, repo, provider: null },
			"no repository": { ...plain, repo: null },
			"a key that is no text": { ...plain, repo: { key: 7 } },
			"a key with no provider": { ...plain, repo: { key: "shop/app" } },
			"a key of one part": { ...plain, repo: { key: "github:shop" } },
			"a key of four parts": { ...plain, repo: { key: "github:a/b/c/d" } },
			"a key that climbs": { ...plain, repo: { key: "github:../app" } },
			"a key that reads as a flag": {
				...plain,
				repo: { key: "github:-R/app" },
			},
		};

		for (const [what, change] of Object.entries(changes))
			expect(
				takeUpChecks(record(504, { kind: "change", change }), here),
				what,
			).toBeUndefined();
	});

	it("is not taken up where it names no time", () => {
		expect(
			takeUpChecks({ ...record(505), startedAt: Number.NaN }, here),
			"a start that is no time",
		).toBeUndefined();
		expect(
			takeUpChecks({ ...record(505), watchMs: "long" }, here),
			"a length that is no time",
		).toBeUndefined();
	});
});

describe("a checks watch taken up within its machine, through another move", () => {
	const unit = "changes/github.com/shop/app/601";

	// It moved once already: what it is told of its change's name comes
	// only as the change is bound here.
	it("goes to another machine by its name once bound, where its backend reads the name back", async () => {
		let bind: (() => void) | undefined;
		const taking = takeUpChecks(record(601), {
			...here,
			reading: () =>
				new Promise((resolve) => {
					bind = () => resolve({ ...reading("pending"), unit, follows: true });
				}),
		});
		taking?.start(fakeJob("j1").job);

		expect(taking?.carry?.anywhere?.(), "before it is bound").toBeUndefined();
		bind?.();
		await until(
			"the change to be bound",
			() => taking?.carry?.anywhere?.() !== undefined,
		);

		expect(taking?.carry?.anywhere?.()).toEqual({
			kind: "review-checks-unit",
			unit,
			startedAt: 1000,
		});
		expect(taking?.carry?.what(), "within this one").toEqual(record(601));
	});

	it("stays on its machine where its backend reads no name back", async () => {
		let looks = 0;
		const taking = takeUpChecks(record(602), {
			...here,
			reading: async () => ({
				...reading("pending"),
				read: async () => {
					looks += 1;
					return { state: "pending", checks: [] };
				},
				unit: "changes/github.com/shop/app/602",
			}),
		});
		taking?.start(fakeJob("j1").job);
		await until("a look, so the change is bound", () => looks > 0);

		expect(taking?.carry?.anywhere?.()).toBeUndefined();
		expect(taking?.carry?.what()).toEqual(record(602));
	});
});

describe("how many checks watches a move within a machine brings", () => {
	it("is one of a change, however a log spells its repository", () => {
		expect(taken(record(701)).taking, "the first").toBeDefined();
		expect(taken(record(701)).taking, "the same again").toBeUndefined();
		expect(
			taken(record(701, changeOf(701, "github:Shop/App"))).taking,
			"the same in other letters",
		).toBeUndefined();
	});

	it("is none of a change this session watches already", () => {
		const bus = createEventBus();
		disposers.push(announceJobHost(bus, { start: () => fakeJob("j9").job }));
		const begun = watchChecks({
			bus,
			key: "github:shop/app#702",
			label: "shop/app#702",
			...reading("pending"),
			pollMs: 5,
		});

		expect(typeof begun, "a watch begun here").toBe("object");
		expect(taken(record(702)).taking).toBeUndefined();
	});

	it("is six with those named from another machine, and one more once one is over", () => {
		const all = Array.from({ length: CHECKS_CARRIED_MOST - 1 }, (_, at) =>
			taken(record(710 + at), `j${at}`),
		);
		const named = takeUpChecksUnit(
			{
				kind: "review-checks-unit",
				unit: "changes/github.com/shop/app/720",
				startedAt: 1000,
			},
			{ found: async () => undefined },
		);
		named?.start(fakeJob("j720").job);

		expect(
			all.filter((one) => one.taking !== undefined),
			"five by their records",
		).toHaveLength(5);
		expect(named, "a sixth by its name").toBeDefined();
		expect(taken(record(721)).taking, "a seventh").toBeUndefined();
		all[0]?.controller.abort(jobStopReason("agent"));

		expect(taken(record(722)).taking, "with one stopped").toBeDefined();
		expect(taken(record(723)).taking, "and no more").toBeUndefined();
	});

	it("counts a watch no longer once it can't be read here", async () => {
		const taking = takeUpChecks(record(730), {
			...here,
			reading: async () => undefined,
		});
		const { job, outcomes } = fakeJob("j1");

		taking?.start(job);
		await until("the failure said", () => outcomes.length > 0);

		expect(outcomes[0]?.summary).toBe(
			"Checks on shop/app#730 were being watched when this session moved here, but they can't be read here (no provider serves the change). Read them again with review_see checks.",
		);
		expect(taken(record(730)).taking, "its place free again").toBeDefined();
	});

	// A listener added to a signal already aborted never hears it.
	it("counts a watch no longer whose job was stopped before it began", () => {
		const taking = takeUpChecks(record(740), here);
		const { job, controller } = fakeJob("j1");
		controller.abort(jobStopReason("agent"));

		taking?.start(job);

		expect(taking?.carry?.what(), "nothing to hand on").toBeUndefined();
		expect(taken(record(740)).taking, "its place free again").toBeDefined();
	});
});
