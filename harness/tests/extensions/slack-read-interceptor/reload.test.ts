/**
 * A watch for word of a Slack thread outlives the load that began it,
 * and so do its timers. pi makes that load's `pi` throw at any use once
 * it has replaced it, so a watch left with no watcher, looking for one
 * on its clock, asks a bus that throws until the next load's start
 * hands it a watcher. On 15 December 2026 such a look, thrown from a
 * timer where nothing catches, ended a session as it reloaded.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import slackReadInterceptor from "../../../extensions/slack-read-interceptor/index.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { announceJobHost } from "../../../lib/jobs/index.ts";
import { APART_MS } from "../../../lib/mesh/read-watching.ts";
import { announceSenseWatcher } from "../../../lib/mesh/sense-watch.ts";
import { REARM_EVERY_MS } from "../../../lib/mesh/unit-word.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import {
	latest,
	standInJobs,
	standInWatcher,
} from "../../support/sense-stand-ins.ts";
import { installTestHost } from "../../support/session-host.ts";
import { stands, UNIT } from "./stand-ins.ts";

let host: ReturnType<typeof installTestHost>;
let jobs: ReturnType<typeof standInJobs>;

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date", "setTimeout", "clearTimeout"] });
	host = installTestHost();
	jobs = standInJobs();
});

afterEach(() => {
	jobs.stop();
	host.dispose();
	vi.useRealTimers();
});

/** A read of the thread, as pi hands a tool's result to its hooks. */
const THREAD = {
	type: "tool_result",
	toolCallId: "t1",
	toolName: "slack_read_thread",
	input: { channel_id: "C0123ABCD", message_ts: "1744741123.450239" },
	isError: false,
	details: undefined,
	content: [{ type: "text", text: "three messages" }],
};

/**
 * A load of the extension over a bus of its own, with a watcher and
 * the job host answering on it, until pi replaces it: every use of
 * its bus then throws as pi's does.
 */
function load() {
	const senses = standInWatcher();
	const { events } = fakePi();
	let replaced = false;
	const live = () => {
		if (replaced) {
			throw new Error(
				"This extension ctx is stale after session replacement or reload.",
			);
		}
	};
	const pi: FakePi = fakePi({
		events: {
			emit: (channel, data) => {
				live();
				events.emit(channel, data);
			},
			on: (channel, handler) => {
				live();
				return events.on(channel, handler);
			},
		},
	});
	announceSenseWatcher(events, () => senses.watcher);
	announceJobHost(events, jobs.host);
	slackReadInterceptor(pi, { settled: async () => ({ workspace: "acme" }) });
	return {
		senses,
		/** Start its session, or start it again as a reload does. */
		started: async () => {
			const [start] = pi.recorded.handlers.get("session_start") ?? [];
			const ui = { notify: () => {} };
			await withSession("a", () => Promise.resolve(start?.({}, { ui })));
		},
		/** Hand it a read, as a look of its own after the last. */
		handed: (event: unknown) => {
			const [hook] = pi.recorded.handlers.get("tool_result") ?? [];
			if (hook === undefined) throw new Error("no tool_result hook");
			vi.setSystemTime(Date.now() + APART_MS);
			return withSession("a", () => Promise.resolve(hook(event, {})));
		},
		/** What pi does to a load once its shutdown has run. */
		replace: () => {
			replaced = true;
		},
	};
}

/** What `act` threw, or nothing. */
function thrownBy(act: () => void): unknown {
	try {
		act();
		return undefined;
	} catch (error) {
		return error;
	}
}

describe("a watch for word of a Slack thread, through a reload", () => {
	it("looks for a watcher on the bus of a load pi has replaced with no throw, and watches on through the next load's", async () => {
		const old = load();
		await old.started();
		await old.handed(THREAD);
		const second = old.handed(THREAD);
		await stands(latest(old.senses));
		await second;
		// The old load's watcher ends with it, and pi replaces its bus.
		latest(old.senses).heard.lost("the load that watched it ended");
		old.replace();

		const looked = thrownBy(() => vi.advanceTimersByTime(REARM_EVERY_MS));
		const next = load();
		await next.started();

		expect(looked, "what its look for a watcher threw").toBeUndefined();
		expect(next.senses.live().map((one) => one.said)).toEqual([
			`${UNIT} on=latest,replies`,
		]);
		expect(jobs.started, "the one job it promised word under").toHaveLength(1);
		expect(jobs.outcomes, "what that job has said").toEqual([]);
	});
});
