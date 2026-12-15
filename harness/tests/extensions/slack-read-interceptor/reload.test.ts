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
import { REARM_EVERY_MS, REARM_MS } from "../../../lib/mesh/unit-word.ts";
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
 * A load of the extension over a bus of its own, with the job host
 * answering on it and, unless `answering` says not yet, a watcher,
 * until pi replaces it: every use of its bus then throws as pi's does.
 */
function load(answering = true) {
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
	const answers = () => {
		announceSenseWatcher(events, () => senses.watcher);
	};
	if (answering) answers();
	announceJobHost(events, jobs.host);
	slackReadInterceptor(pi, { settled: async () => ({ workspace: "acme" }) });
	return {
		senses,
		/** Have its watcher answer from now, as the mesh's does once begun. */
		answers,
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

/**
 * A load whose watch for word of the thread was promised under a job,
 * its watcher then gone with it and its bus replaced by pi.
 */
async function replacedWhileWatching() {
	const old = load();
	await old.started();
	await old.handed(THREAD);
	const second = old.handed(THREAD);
	await stands(latest(old.senses));
	await second;
	latest(old.senses).heard.lost("the load that watched it ended");
	old.replace();
	return old;
}

const SENSE = `${UNIT} on=latest,replies`;

describe("a watch for word of a Slack thread, through a reload", () => {
	it("looks for a watcher on the bus of a load pi has replaced with no throw, and watches on through the next load's", async () => {
		await replacedWhileWatching();

		const looked = thrownBy(() => vi.advanceTimersByTime(REARM_EVERY_MS));
		const next = load();
		await next.started();

		expect(looked, "what its look for a watcher threw").toBeUndefined();
		expect(next.senses.live().map((one) => one.said)).toEqual([SENSE]);
		expect(jobs.started, "the one job it promised word under").toHaveLength(1);
		expect(jobs.outcomes, "what that job has said").toEqual([]);
	});

	// The mesh's watcher answers only once its own start has run, which
	// may be after this extension's: the look that began on the replaced
	// bus is then the only thing that finds it.
	it("looks on past a replaced bus, and takes a watcher that answers only after the next load's start", async () => {
		await replacedWhileWatching();
		vi.advanceTimersByTime(REARM_EVERY_MS);
		const next = load(false);
		await next.started();
		const before = next.senses.live().map((one) => one.said);

		next.answers();
		vi.advanceTimersByTime(REARM_EVERY_MS);

		expect(before, "watched before a watcher answers").toEqual([]);
		expect(next.senses.live().map((one) => one.said)).toEqual([SENSE]);
		expect(jobs.outcomes, "what its job has said").toEqual([]);
	});

	it("says nothing tells of the thread a minute after its watcher went, where no load takes it up", async () => {
		await replacedWhileWatching();

		const looked = thrownBy(() => vi.advanceTimersByTime(REARM_MS));

		expect(looked, "what its looks for a watcher threw").toBeUndefined();
		expect(jobs.outcomes).toHaveLength(1);
		expect(jobs.outcomes[0]?.summary).toMatch(
			/^Nothing on this machine tells of .* any more\. /,
		);
	});
});
