/**
 * The compaction classifier's firings are counted: each compaction the
 * selection was asked to quote for is a line in the machine's file,
 * fired where it had a classifier to choose with, and a machine whose
 * compactions never have one says so once. The seeded case is the
 * fault of 15 December 2026: no classifier with credentials.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fakePi } from "../../support/fake-pi.ts";
import { keptIn, scratchFolder } from "../../support/firings-scratch.ts";

/** Each notice put on the desktop. */
const raised: { title: string; body?: string }[] = [];
vi.mock("../../../lib/internal/away/notify.ts", async (original) => ({
	...(await original<object>()),
	notify: async (notice: { title: string; body?: string }) => {
		raised.push(notice);
		return {};
	},
}));

const { default: firingsWorkflow } = await import(
	"../../../extensions/firings-workflow/index.ts"
);
const { registerClassifierCount } = await import(
	"../../../extensions/firings-workflow/classifier.ts"
);
const { firingsFolder } = await import("../../../lib/internal/firings/kept.ts");
const { silentMark } = await import("../../../lib/internal/firings/silence.ts");

/** The selection's record where no classifier had credentials. */
const NONE = {
	unavailable: "no Jev classifier has credentials",
	store: "session",
	budget: 3000,
	candidates: 0,
	chosen: 0,
	untagged: 41,
	nothingQuoted: "no classifier tagged what was dropped",
};

/** The selection's record where a classifier chose. */
const CHOSE = {
	label: "anthropic/jev-1",
	store: "session",
	budget: 3000,
	candidates: 18,
	chosen: 6,
	untagged: 0,
};

/** pi's event for a compaction applied, the selection's record as given. */
function compacted(selection?: unknown) {
	return {
		type: "session_compact",
		fromExtension: true,
		reason: "threshold",
		willRetry: false,
		compactionEntry: {
			type: "compaction",
			id: "c1",
			summary: "What was done so far.",
			tokensBefore: 150_000,
			firstKeptEntryId: "m9",
			details: {
				summariser: "harness",
				contributions: selection === undefined ? {} : { selection },
			},
		},
	};
}

/** A session with the classifier's count on it. */
function session(id: string) {
	const said: string[] = [];
	const pi = fakePi();
	const count = registerClassifierCount(pi);
	const ctx = {
		mode: "tui",
		hasUI: true,
		ui: { notify: (text: string) => said.push(text) },
		sessionManager: { getSessionId: () => id },
	};
	const compacts = async (selection?: unknown) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get("session_compact") ?? []) {
			answers.push(await handler(compacted(selection), ctx));
		}
		await count.counted();
		return answers;
	};
	return { pi, ctx, said, compacts };
}

/** The machine's file, a holding a line. */
const kept = () => keptIn(firingsFolder());

const root = scratchFolder("firings-classifier-");
beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(new Date("2026-12-15T12:00:00.000Z"));
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
	vi.stubEnv("PI_COMPACTION_CLASSIFIER", "");
	raised.length = 0;
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("the seeded cases", () => {
	it("a machine whose compactions have no classifier says so once", async () => {
		const sessions = ["a", "b", "c", "d"].map((id) => session(id));

		for (const { compacts } of sessions) await compacts(NONE);

		expect(kept()).toEqual(
			["a", "b", "c", "d"].map((id) => ({
				at: "2026-12-15T12:00:00.000Z",
				mechanism: "classifier",
				fired: 0,
				session: id,
				why: "no Jev classifier has credentials",
			})),
		);
		expect(raised).toEqual([
			{
				title: "Compactions are quoting nothing of what they drop",
				body:
					"3 compactions in the last day had no classifier to choose what " +
					"to quote, so each kept its summary and none of the words it " +
					"dropped. Why, as the selection gives it: «no Jev classifier has " +
					"credentials». There is nothing to press: ask a session to mend it.",
				urgency: "normal",
			},
		]);
		expect(sessions.map(({ said }) => said.length)).toEqual([0, 0, 1, 0]);
	});

	it("a compaction whose selection had a classifier is counted as fired, and ends the silence", async () => {
		for (const id of ["a", "b", "c"]) await session(id).compacts(NONE);
		expect(
			existsSync(silentMark(firingsFolder(), "classifier")),
			"the mark, the silence raised",
		).toBe(true);

		await session("d").compacts(CHOSE);

		expect(kept().at(-1)).toEqual({
			at: "2026-12-15T12:00:00.000Z",
			mechanism: "classifier",
			fired: 1,
			session: "d",
		});
		expect(
			existsSync(silentMark(firingsFolder(), "classifier")),
			"the mark, once the classifier chose",
		).toBe(false);
	});
});

describe("counting a compaction", () => {
	it("counts nothing where the classifier is switched off on purpose", async () => {
		vi.stubEnv("PI_COMPACTION_CLASSIFIER", "off");

		await session("off").compacts({
			unavailable: "PI_COMPACTION_CLASSIFIER is off",
		});

		expect(kept()).toEqual([]);
	});

	it("counts nothing where excerpts are switched off", async () => {
		await session("no-budget").compacts({ ...CHOSE, nothingQuoted: "off" });

		expect(kept()).toEqual([]);
	});

	it("counts nothing for a compaction the selection was not asked about", async () => {
		await session("pi-summarised").compacts();

		expect(kept()).toEqual([]);
	});

	it("leaves the warmer's silence to the warmer's own lines", async () => {
		for (const id of ["a", "b", "c"]) await session(id).compacts(NONE);

		expect(
			existsSync(silentMark(firingsFolder(), "warmer")),
			"the warmer's mark",
		).toBe(false);
	});
});

describe("hurting nothing", () => {
	it("answers nothing to pi, writes no entry and sends no message", async () => {
		const { pi, compacts } = session("quiet");

		expect(await compacts(NONE)).toEqual([undefined]);

		expect(pi.recorded.entries).toEqual([]);
		expect(pi.recorded.emitted).toEqual([]);
		expect(pi.recorded.sent).toEqual([]);
		expect(pi.recorded.sentAsUser).toEqual([]);
		expect(pi.recorded.tools).toEqual([]);
	});

	it("breaks no compaction where its file can't be written", async () => {
		writeFileSync(join(root(), "state"), "a file where the state folder goes");
		const { said, compacts } = session("fenced");

		for (let n = 0; n < 4; n += 1) await compacts(NONE);

		expect(raised).toEqual([]);
		expect(said).toEqual([]);
	});

	it("breaks no compaction where the session can no longer say who it is", async () => {
		const { ctx, compacts } = session("stale");
		ctx.sessionManager.getSessionId = () => {
			throw new Error("the context is stale after session replacement");
		};

		await compacts(NONE);

		expect(kept()).toEqual([]);
	});
});

describe("the extension", () => {
	it("counts the classifier beside the warmer", async () => {
		const pi = fakePi();
		firingsWorkflow(pi);
		const ctx = {
			mode: "tui",
			hasUI: false,
			sessionManager: { getSessionId: () => "whole", getEntries: () => [] },
		};

		for (const handler of pi.recorded.handlers.get("session_compact") ?? []) {
			await handler(compacted(NONE), ctx);
		}
		await vi.waitFor(() => expect(kept()).toHaveLength(1));

		expect(kept().map((row) => row.mechanism)).toEqual(["classifier"]);
	});
});
