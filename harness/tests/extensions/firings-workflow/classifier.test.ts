/**
 * The compaction classifier's firings are counted: each compaction the
 * selection was asked to quote for is a line in the machine's file,
 * fired where it had a classifier to choose with, and a machine whose
 * compactions never have one says so once. The seeded case is the
 * fault of 15 December 2026: no classifier with credentials.
 */

import { existsSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fakePi } from "../../support/fake-pi.ts";
import { keptIn, scratchFolder } from "../../support/firings-scratch.ts";

/** Each notice put on the desktop, and whether the desktop answers. */
const raised: { title: string; body?: string }[] = [];
const desktop = { answers: true };
vi.mock("../../../lib/internal/away/notify.ts", async (original) => ({
	...(await original<object>()),
	notify: (notice: { title: string; body?: string }) => {
		raised.push(notice);
		return desktop.answers ? Promise.resolve({}) : new Promise(() => {});
	},
}));

const { default: firingsWorkflow } = await import(
	"../../../extensions/firings-workflow/index.ts"
);
const { registerClassifierCount } = await import(
	"../../../extensions/firings-workflow/classifier.ts"
);
const { countAndTell } = await import(
	"../../../extensions/firings-workflow/notice.ts"
);
const { firingsFolder, keepHeld } = await import(
	"../../../lib/internal/firings/kept.ts"
);
const { silentMark } = await import("../../../lib/internal/firings/silence.ts");

/** The selection's record where no classifier had credentials. */
const NONE = {
	unavailable: "no Jev classifier has credentials",
	store: "session",
	budget: 3000,
	candidates: 0,
	chosen: 0,
	untagged: 41,
	nothingQuoted: "untagged",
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
	/** pi saying a compaction was applied, back as soon as it is answered. */
	const applied = async (selection?: unknown) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get("session_compact") ?? []) {
			answers.push(await handler(compacted(selection), ctx));
		}
		return answers;
	};
	/** A compaction applied, back once it is counted. */
	const compacts = async (selection?: unknown) => {
		const answers = await applied(selection);
		await count.counted();
		return answers;
	};
	/** pi saying the session ends. */
	const ends = async (reason: string) => {
		for (const handler of pi.recorded.handlers.get("session_shutdown") ?? []) {
			await handler({ type: "session_shutdown", reason }, ctx);
		}
	};
	return { pi, ctx, said, applied, compacts, ends };
}

/** A line of the machine's file, as some session kept it. */
const line = (mechanism: string, fired: number, session = "earlier") => ({
	at: "2026-12-15T11:00:00.000Z",
	mechanism,
	fired,
	session,
});

/** The machine's file, a holding a line. */
const kept = () => keptIn(firingsFolder());

const root = scratchFolder("firings-classifier-");
beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(new Date("2026-12-15T12:00:00.000Z"));
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
	vi.stubEnv("PI_COMPACTION_CLASSIFIER", "");
	raised.length = 0;
	desktop.answers = true;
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
		await session("no-budget").compacts({ budget: 0, nothingQuoted: "off" });

		expect(kept()).toEqual([]);
	});

	it("counts nothing for a compaction the selection was not asked about", async () => {
		await session("pi-summarised").compacts();

		expect(kept()).toEqual([]);
	});

	it("counts nothing where no classifier was had and an earlier one's choice was still quoted", async () => {
		await session("old-tags").compacts({ ...NONE, candidates: 5, chosen: 2 });

		expect(kept()).toEqual([]);
	});

	it("reads its silence from its own lines, whatever the warmer's say", async () => {
		for (const fired of [0, 0, 1]) {
			await keepHeld(firingsFolder(), line("warmer", fired));
		}
		const { compacts } = session("beside-the-warmer");

		await compacts(NONE);
		expect(raised, "after one compaction and the warmer's two").toEqual([]);
		await compacts(NONE);
		await compacts(NONE);

		expect(
			raised.map((notice) => notice.title),
			"after three, the warmer having fired",
		).toEqual(["Compactions are quoting nothing of what they drop"]);
	});

	it("has kept a compaction a shutdown follows by the time the shutdown is over", async () => {
		const { applied, ends } = session("going");

		await applied(NONE);
		await ends("quit");

		expect(kept().map((row) => row.session)).toEqual(["going"]);
	});

	it("keeps both lines where a session counts two in one moment at the file's bound", async () => {
		const ctx = session("at-the-bound").ctx as unknown as ExtensionContext;
		await keepHeld(firingsFolder(), line("warmer", 1));
		const file = join(firingsFolder(), "firings.jsonl");
		writeFileSync(file, `${" ".repeat(1024 * 1024)}\n`, { flag: "a" });

		await Promise.all([
			countAndTell(line("warmer", 1, "at-the-bound"), ctx),
			countAndTell(line("classifier", 1, "at-the-bound"), ctx),
		]);

		expect(kept().map((row) => row.mechanism)).toEqual([
			"warmer",
			"classifier",
		]);
		expect(
			statSync(`${file}.1`).size,
			"the size of what was moved aside",
		).toBeGreaterThan(1024 * 1024);
	});
});

describe("hurting nothing", () => {
	it("answers pi before anything is kept, and without waiting on the desktop", async () => {
		for (const id of ["a", "b"]) await session(id).compacts(NONE);
		desktop.answers = false;
		const { said, applied } = session("third");

		expect(await applied(NONE)).toEqual([undefined]);
		expect(kept(), "the file as pi is answered").toHaveLength(2);

		await vi.waitFor(() => expect(said).toHaveLength(1));
		expect(kept()).toHaveLength(3);
	});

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
