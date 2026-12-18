/**
 * A round asks only the reviewers it names.
 *
 * Twice a session meant a thin round of two and paid for four: it
 * passed `who` with an empty object for each of the two it wanted,
 * `who` changed nothing and left nobody out, and the whole roster ran
 * without a word. So a round can name whom it asks, a `who` that
 * changes nothing is refused naming the way to ask fewer, and the
 * round's record says who was left out.
 */

import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { askOnly } from "../../../../lib/core/review/ask/roster.ts";
import type {
	AskRun,
	ChangeRef,
	Participant,
} from "../../../../lib/core/review/index.ts";
import {
	collectRound,
	createFindingStore,
	describeRun,
	overrideRoster,
	roundAnswer,
	runCouncil,
	startCouncil,
} from "../../../../lib/core/review/index.ts";

/** A roster of four reviewers and a judge, as the built-in one is. */
const ROSTER = {
	reviewers: [
		{ id: "hawk", persona: "architect" },
		{ id: "owl", persona: "test-skeptic" },
		{ id: "kite" },
		{ id: "wren" },
	] as Participant[],
	judge: { id: "judge" } as Participant,
};

/** A clock that does not move, so ids are predictable. */
const at = () => new Date("2026-08-06T00:00:00.000Z");

/** An answer that raised nothing. */
const NOTHING = { text: JSON.stringify({ findings: [] }) };

/** An answer that raised one finding about a file. */
const raising = (subject: string) => ({
	text: JSON.stringify({
		findings: [
			{
				location: { kind: "file", file: "lib/a.ts" },
				label: "issue",
				subject,
				discussion: "because",
			},
		],
	}),
});

/** The roster `only` leaves, or a throw saying why there is none. */
function narrowed(only: readonly string[]) {
	const asked = askOnly(ROSTER, only);
	if ("refusal" in asked) throw new Error(asked.refusal);
	return asked;
}

describe("a round that names whom it asks", () => {
	it("asks those reviewers alone, in the roster's order, and keeps its judge", () => {
		expect(askOnly(ROSTER, ["kite", "hawk"])).toEqual({
			roster: {
				reviewers: [{ id: "hawk", persona: "architect" }, { id: "kite" }],
				judge: { id: "judge" },
			},
			notAsked: ["owl", "wren"],
		});
	});

	it("leaves nobody out when it names every reviewer, once each", () => {
		expect(askOnly(ROSTER, ["hawk", "owl", "kite", "wren", "owl"])).toEqual({
			roster: ROSTER,
			notAsked: [],
		});
	});

	it("is refused for an id the roster lacks, naming the roster's reviewers", () => {
		expect(askOnly(ROSTER, ["hawk", "hawkk"])).toEqual({
			refusal:
				'This roster has no reviewer called "hawkk". Its reviewers are ' +
				'"hawk", "owl", "kite", "wren": name the ones to ask in `only` ' +
				"by those ids.",
		});
	});

	it("is refused for the judge, whom a council never asks", () => {
		expect(askOnly(ROSTER, ["judge"])).toEqual({
			refusal:
				'This roster has no reviewer called "judge", which is its judge ' +
				'and is asked by action judge. Its reviewers are "hawk", "owl", ' +
				'"kite", "wren": name the ones to ask in `only` by those ids.',
		});
	});

	it("is refused when it names nobody, which would leave no reviewer", () => {
		expect(askOnly(ROSTER, [])).toEqual({
			refusal:
				"This round's `only` names nobody, which would leave no " +
				'reviewer to ask. Name at least one of "hawk", "owl", "kite", ' +
				'"wren" in it, or leave `only` out to ask them all.',
		});
	});
});

describe("a who that changes nothing", () => {
	it("is refused, saying what who does and that only names who is asked", () => {
		// The call that paid for four, to the letter.
		expect(overrideRoster(ROSTER, { hawk: {}, owl: {} })).toEqual({
			refusal:
				'This round\'s `who` sets nothing for "hawk", "owl": `who` ' +
				"changes a participant's settings for one round and leaves " +
				"nobody out, so the round would ask everybody it asks without " +
				"it. To ask fewer reviewers, name the ones to ask in `only`, " +
				"which council and start take; otherwise give each entry a " +
				"setting to change, or leave it out.",
		});
	});

	it("is refused beside an entry that changes something", () => {
		expect(
			overrideRoster(ROSTER, { hawk: { thinkingLevel: "xhigh" }, owl: {} }),
		).toEqual({
			refusal: expect.stringContaining('sets nothing for "owl":'),
		});
	});

	it("is an entry whose every setting is left unsaid", () => {
		expect(
			overrideRoster(ROSTER, { hawk: { thinkingLevel: undefined } }),
		).toEqual({ refusal: expect.stringContaining('sets nothing for "hawk"') });
	});

	it("still takes an entry that changes one setting", () => {
		expect(overrideRoster(ROSTER, { hawk: { answerMs: 0 } })).toEqual({
			roster: expect.objectContaining({
				reviewers: expect.arrayContaining([
					{ id: "hawk", persona: "architect", answerMs: 0 },
				]),
			}),
		});
	});
});

describe("what a round that named whom it asks costs and keeps", () => {
	it("starts as many reviewers as it named, and no more", async () => {
		const started: string[] = [];
		const { roster, notAsked } = narrowed(["hawk", "kite"]);

		const { run, started: running } = await startCouncil(
			{ roster, prompt: "read it", seq: 1, notAsked },
			{
				now: at,
				async start(participant) {
					started.push(participant.id);
				},
			},
		);

		expect(started).toEqual(["hawk", "kite"]);
		expect(running).toBe(2);
		expect(run.participants.map((one) => one.id)).toEqual(["hawk", "kite"]);
		expect(run.notAsked).toEqual(["owl", "wren"]);
	});

	it("asks as many reviewers as it named when it waits for them", async () => {
		const asked: string[] = [];
		const { roster, notAsked } = narrowed(["owl"]);

		const { run } = await runCouncil(
			{ roster, prompt: "read it", seq: 1, notAsked },
			{
				now: at,
				async ask(participant) {
					asked.push(participant.id);
					return NOTHING;
				},
				record: async () => [],
			},
		);

		expect(asked).toEqual(["owl"]);
		expect(run.participants.map((one) => one.id)).toEqual(["owl"]);
		expect(run.notAsked).toEqual(["hawk", "kite", "wren"]);
	});

	it("keeps no word of anybody left out on a round that asked them all", async () => {
		const { run } = await startCouncil(
			{ roster: ROSTER, prompt: "read it", seq: 1, notAsked: [] },
			{ now: at, async start() {} },
		);

		expect(run).not.toHaveProperty("notAsked");
	});

	it("leaves what an earlier round's reviewers raised as it was held", async () => {
		const root = await mkdtemp(join(tmpdir(), "asks-only-findings-"));
		const change: ChangeRef = {
			provider: "github",
			repo: { key: "github:o/r" },
			id: "1",
			label: "o/r#1",
		};
		const store = createFindingStore(root);
		const deps = {
			now: at,
			record: (findings: Parameters<typeof store.record>[1]) =>
				store.record(change, findings),
			async ask(participant: Participant) {
				return raising(`${participant.id} saw it`);
			},
		};
		try {
			await runCouncil({ roster: ROSTER, prompt: "read it", seq: 1 }, deps);
			const earlier = await store.list(change);
			const { roster, notAsked } = narrowed(["hawk"]);

			await runCouncil({ roster, prompt: "read it", seq: 2, notAsked }, deps);

			const held = await store.list(change);
			expect(earlier.map((one) => one.subject)).toEqual([
				"hawk saw it",
				"owl saw it",
				"kite saw it",
				"wren saw it",
			]);
			expect(held.slice(0, earlier.length)).toEqual(earlier);
			expect(held.slice(earlier.length).map((one) => one.id)).toEqual([5]);
		} finally {
			await rm(root, { recursive: true, force: true });
		}
	});

	it("still says who was left out once it is collected from disk", async () => {
		const { roster, notAsked } = narrowed(["hawk", "kite"]);
		const { run: opened } = await startCouncil(
			{ roster, prompt: "read it", seq: 1, notAsked },
			{ now: at, async start() {} },
		);

		const { run } = await collectRound(
			opened,
			new Map([
				["hawk", NOTHING],
				["kite", NOTHING],
			]),
			{ record: async () => [] },
		);

		expect(run.notAsked).toEqual(["owl", "wren"]);
	});
});

describe("what a round that named whom it asks says", () => {
	/** A settled council of two that left two of its roster out. */
	const RUN: AskRun = {
		id: "council-20260806T000000000-000001",
		round: "council",
		startedAt: "2026-08-06T00:00:00.000Z",
		participants: [
			{ id: "hawk", role: "reviewer" },
			{ id: "kite", role: "reviewer" },
		],
		outcomes: [
			{ participantId: "hawk", findingIds: [1] },
			{ participantId: "kite", findingIds: [] },
		],
		notAsked: ["owl", "wren"],
	};

	/** The line that says who was asked and who was left out. */
	const SAID =
		'  asked only "hawk", "kite", as `only` named; left out "owl", "wren"';

	it("names who was asked and who was left out, in the listing of rounds", () => {
		expect(describeRun(RUN).split("\n")).toEqual([
			"council-20260806T000000000-000001: 2/2 answered, 1 finding",
			SAID,
		]);
	});

	it("names them in its answer too, straight under its first line", () => {
		expect(roundAnswer(RUN).map((line) => line.text)[1]).toBe(SAID);
	});

	it("says nothing of it for a round that asked its whole roster", () => {
		const { notAsked: _all, ...whole } = RUN;

		expect(describeRun(whole)).toBe(
			"council-20260806T000000000-000001: 2/2 answered, 1 finding",
		);
	});

	it("says nothing of it for a record whose list is torn", () => {
		const torn = { ...RUN, notAsked: "owl" } as unknown as AskRun;

		expect(describeRun(torn)).toBe(
			"council-20260806T000000000-000001: 2/2 answered, 1 finding",
		);
	});
});
