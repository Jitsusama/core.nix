/**
 * The extension counts a conversation's reads of a change from each
 * tool result, finds the session's watcher and job host over pi's bus,
 * and says beside the second read that word of the change will come.
 * The reads are a made-up host's, registered over that bus as another
 * package's would be, and GitHub's, which the extension knows itself.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import changeReadInterceptor from "../../../extensions/change-read-interceptor/index.ts";
import { WORD_WORK } from "../../../extensions/change-read-interceptor/word.ts";
import { registerChangeReadHost } from "../../../lib/change-reads/index.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { announceJobHost } from "../../../lib/jobs/index.ts";
import { offerCarried } from "../../../lib/jobs/take-up.ts";
import { APART_MS } from "../../../lib/mesh/read-watching.ts";
import { announceSenseWatcher } from "../../../lib/mesh/sense-watch.ts";
import { SHOAL, skiff } from "../../support/change-read-host.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import { standInJobs, standInWatcher } from "../../support/sense-stand-ins.ts";
import { installTestHost } from "../../support/session-host.ts";
import { moves, UNIT } from "./stand-ins.ts";

let host: ReturnType<typeof installTestHost>;
let pi: FakePi;
let senses: ReturnType<typeof standInWatcher>;
let jobs: ReturnType<typeof standInJobs>;
/** Whether the session's cell answers with a watcher. */
let sensing: boolean;

beforeEach(() => {
	// The date alone, so each read can be a look of its own.
	vi.useFakeTimers({ toFake: ["Date"] });
	host = installTestHost();
	senses = standInWatcher();
	jobs = standInJobs();
	sensing = true;
	pi = loaded();
	registerChangeReadHost(pi.events, SHOAL);
});

/**
 * A pi the extension is loaded into, with the session's watcher and
 * job host on its bus and whatever `before` put there first.
 */
function loaded(before: (bus: FakePi["events"]) => void = () => {}): FakePi {
	const into = fakePi();
	before(into.events);
	announceSenseWatcher(into.events, () =>
		sensing ? senses.watcher : undefined,
	);
	announceJobHost(into.events, jobs.host);
	changeReadInterceptor(into);
	return into;
}

afterEach(() => {
	jobs.stop();
	host.dispose();
	vi.useRealTimers();
});

/** A tool's result as pi hands one to its hooks. */
function result(toolName: string, input: unknown, isError = false) {
	return {
		type: "tool_result",
		toolCallId: "t1",
		toolName,
		input,
		isError,
		details: undefined,
		content: [{ type: "text", text: "state: pending" }],
	};
}

/**
 * Hand a result to the extension in `session`, as a look of its own
 * twenty seconds after the last, answering what it returns.
 */
function handed(event: unknown, session = "a", into = pi): Promise<unknown> {
	const [hook] = into.recorded.handlers.get("tool_result") ?? [];
	if (hook === undefined) throw new Error("no tool_result hook");
	vi.setSystemTime(Date.now() + APART_MS);
	return withSession(session, () => Promise.resolve(hook(event, {})));
}

const STATUS = result("bash", { command: "tern view 12" });

describe("the change read interceptor", () => {
	it("leaves a first read as it is, and follows a second with the note", async () => {
		expect(await handed(STATUS)).toBeUndefined();

		const second = handed(STATUS);
		const [watched] = senses.watches;
		if (watched === undefined) throw new Error("no sense was said");
		moves(watched, { checks: "pending" });

		expect(watched.said).toBe(`${UNIT} on=checks,state,queue`);
		expect(await second).toEqual({
			content: [
				{ type: "text", text: "state: pending" },
				{
					type: "text",
					text: expect.stringMatching(
						/^\n\[harness\] This session has read the state of tideline\/skiff#12 more than once in ten minutes\. .*\(job j1\)/,
					),
				},
			],
		});
	});

	it("counts a read by another tool or another form of the command with it", async () => {
		await handed(STATUS);

		void handed(result("shoal_change", { numbers: [12] }));

		expect(senses.watches).toHaveLength(1);
	});

	it("counts GitHub's reads with no host registered, and no other host's", async () => {
		const alone = loaded();
		const checks = result("bash", {
			command: "gh pr checks 7 -R tideline/skiff",
		});

		await handed(STATUS, "a", alone);
		expect(await handed(STATUS, "a", alone)).toBeUndefined();
		expect(senses.watches).toEqual([]);

		await handed(checks, "a", alone);
		void handed(checks, "a", alone);
		expect(senses.watches.map((one) => one.said)).toEqual([
			"changes/github.com/tideline/skiff/7 on=checks,state,queue",
		]);
	});

	it("keeps GitHub's reads its own, whatever registers under their id", async () => {
		const none = { id: "github", reads: () => [], readOf: () => undefined };
		const taken = loaded((bus) => registerChangeReadHost(bus, none));
		registerChangeReadHost(taken.events, none);
		const checks = result("bash", {
			command: "gh pr checks 7 -R tideline/skiff",
		});

		await handed(checks, "a", taken);
		void handed(checks, "a", taken);

		expect(senses.watches.map((one) => one.said)).toEqual([
			"changes/github.com/tideline/skiff/7 on=checks,state,queue",
		]);
	});

	it("takes a host that registered before the extension loaded", async () => {
		const late = loaded((bus) => registerChangeReadHost(bus, SHOAL));

		await handed(STATUS, "a", late);
		void handed(STATUS, "a", late);

		expect(senses.watches.map((one) => one.said)).toEqual([
			`${UNIT} on=checks,state,queue`,
		]);
	});

	it("counts each change one call reads, and notes each that is watched", async () => {
		const both = result("bash", {
			command: "tern view 12; tern view 13",
		});
		await handed(both);

		const second = handed(both);
		expect(senses.watches.map((one) => one.said)).toEqual([
			`${UNIT} on=checks,state,queue`,
			`${skiff(13).unit} on=checks,state,queue`,
		]);
		for (const watched of senses.watches) {
			const [unit] = watched.said.split(" ");
			moves(watched, { checks: "pending", unit });
		}

		expect(await second).toMatchObject({
			content: [
				{},
				{
					text: expect.stringMatching(
						/tideline\/skiff#12 more than once[^\n]*\n[^\n]*tideline\/skiff#13 more than once/,
					),
				},
			],
		});
	});

	// `gh pr checks` ends in an error while checks run or fail.
	it("counts a command's read that ended in an error", async () => {
		await handed(result("bash", { command: "tern view 12" }, true));

		void handed(STATUS);

		expect(senses.watches).toHaveLength(1);
	});

	it("counts neither a tool's read that failed nor a call that reads no change", async () => {
		await handed(result("shoal_change", { numbers: [12] }, true));
		await handed(result("bash", { command: "tern run 12" }));
		await handed(result("read", { path: "notes.md" }));

		expect(await handed(STATUS)).toBeUndefined();
		expect(senses.watches).toEqual([]);
	});

	it("counts each conversation's reads apart", async () => {
		await handed(STATUS, "a");

		expect(await handed(STATUS, "b")).toBeUndefined();
		expect(senses.watches).toEqual([]);
	});

	it("says nothing, and starts no job, where the session has no watcher", async () => {
		sensing = false;
		await handed(STATUS);

		expect(await handed(STATUS)).toBeUndefined();
		expect(jobs.started).toEqual([]);
	});

	it("has a new load take up the watches that stand as its session starts", async () => {
		await handed(STATUS);
		const second = handed(STATUS);
		const [watched] = senses.watches;
		if (watched === undefined) throw new Error("no sense was said");
		moves(watched, { checks: "pending" });
		await second;
		const [start] = pi.recorded.handlers.get("session_start") ?? [];

		await withSession("a", () => Promise.resolve(start?.({}, {})));

		expect(senses.watches).toHaveLength(2);
		expect(watched.stopped, "whether the old sense was lowered").toBe(true);
	});

	it("takes up a watch a move carried in, under the job it is given", async () => {
		const taking = withSession("a", () =>
			offerCarried(pi.events, {
				kind: WORD_WORK,
				unit: UNIT,
				startedAt: Date.now(),
			}),
		);
		taking?.start(jobs.adopt("j4"));
		const [watched] = senses.watches;
		if (watched === undefined) throw new Error("no sense was said");
		moves(watched, { checks: "pending" });

		expect(await handed(STATUS)).toMatchObject({
			content: [{}, { text: expect.stringContaining("(job j4)") }],
		});
	});

	// The watch is offered once, so its host registers as it loads.
	it("takes up no watch a move carried in of a host not yet registered", () => {
		const alone = loaded();
		const carried = { kind: WORD_WORK, unit: UNIT, startedAt: Date.now() };
		const offered = (into: FakePi) =>
			withSession("a", () => offerCarried(into.events, carried));

		expect(offered(alone)).toBeUndefined();
		registerChangeReadHost(alone.events, SHOAL);
		expect(offered(alone)).toEqual({
			carry: expect.anything(),
			start: expect.any(Function),
		});
	});
});
