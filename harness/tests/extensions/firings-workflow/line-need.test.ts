/**
 * The lines the person types are counted: what `line-needs-workflow`
 * says of each on the bus is a line in the machine's file, and a
 * machine where lines that ask beyond their session keep going nowhere
 * says so once.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fakePi } from "../../support/fake-pi.ts";
import { keptIn, scratchFolder } from "../../support/firings-scratch.ts";

/** Each notice put on the desktop. */
const raised: { title: string; body?: string }[] = [];
vi.mock("../../../lib/internal/away/notify.ts", async (original) => ({
	...(await original<object>()),
	notify: (notice: { title: string; body?: string }) => {
		raised.push(notice);
		return Promise.resolve({});
	},
}));

const { default: firingsWorkflow } = await import(
	"../../../extensions/firings-workflow/index.ts"
);
const { firingsFolder } = await import("../../../lib/internal/firings/kept.ts");
const { LINE_JUDGE, LINE_NEED, sayLineCounted } = await import(
	"../../../lib/internal/firings/line-need.ts"
);

const NOW = "2026-12-16T04:25:12.000Z";

/** A session with the firings workflow on it, started. */
async function session(id: string) {
	const said: string[] = [];
	const pi = fakePi();
	firingsWorkflow(pi);
	const ctx = {
		mode: "tui",
		hasUI: true,
		ui: { notify: (text: string) => said.push(text) },
		sessionManager: { getSessionId: () => id, getBranch: () => [] },
	};
	const fire = async (event: string, payload: object) => {
		for (const handler of pi.recorded.handlers.get(event) ?? []) {
			await handler({ type: event, ...payload }, ctx);
		}
	};
	await fire("session_start", { reason: "startup" });
	/** A line's count said, back once the session ends and it is kept. */
	const counts = (mechanism: string, fired: number, why?: string) =>
		sayLineCounted(pi.events, {
			at: NOW,
			mechanism,
			fired,
			session: id,
			ref: "ab".repeat(32),
			...(why !== undefined && { why }),
		});
	const ends = (reason = "quit") => fire("session_shutdown", { reason });
	return { pi, said, counts, ends };
}

const kept = () => keptIn(firingsFolder());

const root = scratchFolder("firings-line-need-");
beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(new Date(NOW));
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
	raised.length = 0;
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("the count of the lines the person types", () => {
	it("keeps what is said of a line, named by its sum", async () => {
		const { counts, ends } = await session("a");

		await counts(LINE_JUDGE, 1);
		await counts(LINE_NEED, 1);
		await ends();

		expect(kept()).toEqual(
			[LINE_JUDGE, LINE_NEED].map((mechanism) => ({
				at: NOW,
				mechanism,
				fired: 1,
				session: "a",
				ref: "ab".repeat(32),
			})),
		);
		expect(raised).toEqual([]);
	});

	it("says once that lines asking beyond their session went nowhere", async () => {
		const { counts, ends, said } = await session("a");

		for (let line = 0; line < 4; line += 1) {
			await counts(LINE_NEED, 0, "Not sent: no node answered");
		}
		await ends();

		expect(raised.map(({ title }) => title)).toEqual([
			"Lines you typed that ask beyond their session went nowhere",
		]);
		expect(raised[0]?.body).toContain("3 lines you typed in the last day");
		expect(raised[0]?.body).toContain("«Not sent: no node answered»");
		expect(said).toHaveLength(1);
	});

	it("says once that the lines typed are not being judged", async () => {
		const { counts, ends } = await session("a");

		for (let line = 0; line < 3; line += 1) {
			await counts(LINE_JUDGE, 0, "the session names no realm");
		}
		await ends();

		expect(raised.map(({ title }) => title)).toEqual([
			"The lines you type aren't being read for asks beyond their session",
		]);
	});

	// A line still on its road as the session ends says its rows after
	// this workflow's own end has run, and waits on each being kept.
	it("keeps what is said after its own end has run", async () => {
		const { counts, ends } = await session("a");

		await ends();
		await counts(LINE_JUDGE, 1);

		expect(await kept()).toMatchObject([{ mechanism: LINE_JUDGE, fired: 1 }]);
	});
});
