/**
 * A `review_see checks` watch asks the session's sense watcher for word
 * of its change by the unit its provider names: the join between the
 * tool, the provider and the watcher, which every other case of the
 * watch hands in by hand. The same join carries the watch to another
 * machine by that unit, and finds the change from it where it lands.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { expect, it } from "vitest";
import {
	announceJobHost,
	type Job,
	type JobOutcome,
	type JobSpec,
} from "../../../lib/jobs/host.ts";
import { offerCarried } from "../../../lib/jobs/take-up.ts";
import { announceSenseWatcher } from "../../../lib/mesh/sense-watch.ts";
import { until } from "../../support/until.ts";
import { activate, HEADLESS, toolNamed } from "../support/review-extension.ts";

/** A GitHub change whose checks still run. */
const RUNNING = {
	"Harbour/other/pulls/7": {
		stdout: JSON.stringify({
			number: 7,
			title: "Something else entirely",
			body: "",
			state: "open",
			draft: false,
			merged_at: null,
			user: { login: "someone" },
			base: { ref: "main" },
			head: { ref: "topic", sha: "abc1234" },
			html_url: "https://github.com/Harbour/other/pull/7",
			created_at: "2026-08-01T00:00:00Z",
			updated_at: "2026-08-02T00:00:00Z",
		}),
	},
	statusCheckRollup: {
		stdout: JSON.stringify({
			statusCheckRollup: [{ name: "slow", status: "QUEUED", conclusion: null }],
		}),
	},
};

/** What a node's receptors name that change. */
const NAMED = "changes/github.com/Harbour/other/7";

/** A job host on `bus`, keeping what each watch says a move carries. */
function hosting(bus: EventBus) {
	const specs: JobSpec[] = [];
	const stops: AbortController[] = [];
	announceJobHost(bus, {
		start(spec): Job {
			specs.push(spec);
			const stop = new AbortController();
			stops.push(stop);
			return {
				id: `j${stops.length}`,
				signal: stop.signal,
				finish: () => {},
				onDelivered: () => {},
				withdraw: () => false,
			};
		},
	});
	return { specs, stops };
}

it("says its watch goes to another machine by the unit its provider reads back", async () => {
	const stub = activate(RUNNING);
	const { specs, stops } = hosting(stub.pi.events as unknown as EventBus);

	await toolNamed(stub, "review_see").execute(
		"call-1",
		{ action: "checks", change: "Harbour/other#7", watch: true },
		undefined,
		undefined,
		HEADLESS,
	);
	const carried = specs[0]?.carry?.anywhere?.();
	for (const stop of stops) stop.abort();

	expect(carried).toMatchObject({ kind: "review-checks-unit", unit: NAMED });
});

it("finds the change a watch from another machine names, and reads its checks", async () => {
	const stub = activate({
		statusCheckRollup: {
			stdout: JSON.stringify({
				statusCheckRollup: [
					{ name: "quick", status: "COMPLETED", conclusion: "SUCCESS" },
				],
			}),
		},
	});
	const bus = stub.pi.events as unknown as EventBus;
	const outcomes: JobOutcome[] = [];
	const stop = new AbortController();

	const taking = offerCarried(bus, {
		kind: "review-checks-unit",
		unit: NAMED,
		startedAt: Date.now(),
	});
	taking?.start({
		id: "j1",
		signal: stop.signal,
		finish: (outcome) => outcomes.push(outcome),
		onDelivered: () => {},
		withdraw: () => false,
	});
	await until("the settled result", () => outcomes.length > 0);
	stop.abort();

	expect(outcomes[0]?.summary).toContain(
		"Checks on Harbour/other#7 have settled: passing.",
	);
});

it("asks for word of the change by its provider's unit", async () => {
	const stub = activate(RUNNING);
	const bus = stub.pi.events as unknown as EventBus;
	const stops: AbortController[] = [];
	announceJobHost(bus, {
		start(): Job {
			const stop = new AbortController();
			stops.push(stop);
			return {
				id: `j${stops.length}`,
				signal: stop.signal,
				finish: () => {},
				onDelivered: () => {},
				withdraw: () => false,
			};
		},
	});
	const asked: string[] = [];
	announceSenseWatcher(bus, () => ({
		watch(said) {
			asked.push(said);
			return () => {};
		},
		reads: () => false,
	}));

	await toolNamed(stub, "review_see").execute(
		"call-1",
		{ action: "checks", change: "Harbour/other#7", watch: true },
		undefined,
		undefined,
		HEADLESS,
	);
	for (const stop of stops) stop.abort();

	expect(asked).toEqual([
		"changes/github.com/Harbour/other/7 on=checks,state,queue",
	]);
});
