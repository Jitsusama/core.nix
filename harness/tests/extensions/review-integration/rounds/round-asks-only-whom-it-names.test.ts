/**
 * A council and a background round ask only the reviewers `only` names.
 *
 * Twice a session meant a thin round of two and paid for four: the
 * roster held four, `who` named two with nothing to change, and all
 * four ran. Driven here from the call down to the reviewers started,
 * with the roster read from a config on disk, the ledger kept on disk
 * and only what starts a reviewer stubbed, so what is counted is who a
 * round with `only` starts, what its record keeps and what it answers.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type {
	AgentToolResult,
	ExtensionAPI,
	ToolDefinition,
} from "@earendil-works/pi-coding-agent";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runDir } from "../../../../extensions/review-integration/engine.ts";
import {
	askCouncil,
	retryOne,
	startRound,
} from "../../../../extensions/review-integration/tools/ask-council.ts";
import {
	onlyRefused,
	rosterFromConfig,
	rosterOrThrow,
} from "../../../../extensions/review-integration/tools/ask-roster.ts";
import type { AskParams } from "../../../../extensions/review-integration/tools/ask-round.ts";
import { registerAskTool } from "../../../../extensions/review-integration/tools/ask-tool.ts";
import { createRunStore } from "../../../../lib/core/review/index.ts";
import { loadPackageConfig } from "../../../../lib/internal/config/loader.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";

/** What the stubs record, set fresh for each case. */
const state = vi.hoisted(() => ({
	root: "",
	/** Each reviewer a background round started, by id. */
	started: [] as string[],
	/** Each reviewer a waiting council asked, by id. */
	asked: [] as string[],
}));

vi.mock(
	"../../../../extensions/review-integration/tools/ask-round.ts",
	async (importOriginal) => ({
		...(await importOriginal<
			typeof import("../../../../extensions/review-integration/tools/ask-round.ts")
		>()),
		claimIdentities: async () => undefined,
		chartersFor: async () => new Map(),
		awaitRosterStart: async () => ({}),
	}),
);

vi.mock(
	"../../../../extensions/review-integration/work.ts",
	async (importOriginal) => {
		const { mkdirSync } = await import("node:fs");
		const { join } = await import("node:path");
		return {
			...(await importOriginal<
				typeof import("../../../../extensions/review-integration/work.ts")
			>()),
			treeForRound: async (_repo: unknown, commit: string) => {
				const path = join(state.root, `snapshot-${commit}`);
				mkdirSync(path, { recursive: true });
				return { path };
			},
		};
	},
);

vi.mock("../../../../lib/core/review/index.ts", async (importOriginal) => ({
	...(await importOriginal<
		typeof import("../../../../lib/core/review/index.ts")
	>()),
	guidanceFor: async () => ({}),
	councilPrompt: () => "the council's prompt",
}));

vi.mock(
	"../../../../extensions/review-integration/tools/ask-room.ts",
	async (importOriginal) => ({
		...(await importOriginal<
			typeof import("../../../../extensions/review-integration/tools/ask-room.ts")
		>()),
		roomFor: async () => undefined,
		briefFitsARoom: () => false,
	}),
);

vi.mock(
	"../../../../extensions/review-integration/tools/ask-reviewer.ts",
	async (importOriginal) => ({
		...(await importOriginal<
			typeof import("../../../../extensions/review-integration/tools/ask-reviewer.ts")
		>()),
		reviewersRefused: () => undefined,
		fencePacks: () => [],
		firstResponseOf: async () => true,
		deps: () => ({
			now: () => new Date(),
			record: async () => [],
			ask: async (participant: { id: string }) => {
				state.asked.push(participant.id);
				return { text: JSON.stringify({ findings: [] }) };
			},
		}),
	}),
);

vi.mock("../../../../lib/subagent/index.ts", async (importOriginal) => ({
	...(await importOriginal<
		typeof import("../../../../lib/subagent/index.ts")
	>()),
	getParentPiInstall: () => ({ node: process.execPath, entry: "pi.mjs" }),
	startReviewer: async (asked: { reviewer: { id: string } }) => {
		state.started.push(asked.reviewer.id);
	},
}));

vi.mock(
	"../../../../extensions/review-integration/round-job.ts",
	async (importOriginal) => ({
		...(await importOriginal<
			typeof import("../../../../extensions/review-integration/round-job.ts")
		>()),
		watchStartedRound: () => ({ id: "j7" }),
	}),
);

const HEAD = "aaaaaaaa11111111";
const CHANGE = "o/r#1";

/** A roster of four reviewers and a judge, as the built-in one is. */
const FOUR = {
	reviewers: [{ id: "hawk" }, { id: "owl" }, { id: "kite" }, { id: "wren" }],
	judge: { id: "judge" },
};

/** The change as a round knows it. */
const change = () =>
	({
		provider: "github",
		label: CHANGE,
		id: "1",
		repo: { key: "github:o/r" },
	}) as never;

/** A target bound to the change, at the one head these cases read. */
const bound = () =>
	({
		repo: { key: "github:o/r" },
		provider: { id: "github" },
		proposal: async () => ({
			ref: change(),
			headCommit: HEAD,
			baseCommit: "base0000",
		}),
		diffModel: async () => ({ files: [], at: HEAD }),
	}) as never;

const seat = () => ({ cwd: state.root, place: {}, said: [] }) as never;

/** Write the roster a round here reads, under `review.ask`. */
function configure(ask: unknown = FOUR): string {
	const path = packageConfigPath();
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		JSON.stringify({ version: 1, sections: { review: { ask } } }),
	);
	return path;
}

const council = (params: AskParams) =>
	askCouncil(bound(), change(), { action: "council", ...params }, seat(), {
		progress: () => undefined,
	} as never);

const background = (params: AskParams) =>
	startRound(
		createEventBus(),
		bound(),
		change(),
		{ action: "start", ...params },
		seat(),
	);

/** The rounds the ledger on disk holds for the change. */
const kept = () => createRunStore(runDir()).list(change());

const textOf = (answer: AgentToolResult<unknown>): string =>
	answer.content
		.map((part) => (part.type === "text" ? part.text : ""))
		.join("");

beforeEach(() => {
	state.root = mkdtempSync(join(tmpdir(), "asks-only-"));
	vi.stubEnv("XDG_STATE_HOME", join(state.root, "state"));
	vi.stubEnv("XDG_CONFIG_HOME", join(state.root, "config"));
	state.started = [];
	state.asked = [];
	configure();
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(state.root, { recursive: true, force: true });
});

describe("a background round with only of two", () => {
	it("starts two reviewers, not the four its roster has", async () => {
		const answer = await background({ only: ["kite", "hawk"] });

		expect(state.started).toEqual(["hawk", "kite"]);
		expect(textOf(answer)).toContain("2 reviewers running");
	});

	it("keeps who was asked and who was left out in its record", async () => {
		await background({ only: ["kite", "hawk"] });

		const [run] = await kept();
		expect(run?.participants.map((one) => one.id)).toEqual(["hawk", "kite"]);
		expect(run?.notAsked).toEqual(["owl", "wren"]);
	});

	it("answers with who was asked and who was left out", async () => {
		const answer = await background({ only: ["kite", "hawk"] });

		expect(textOf(answer)).toContain(
			'asked only "hawk", "kite", as `only` named; left out "owl", "wren"',
		);
	});

	it("starts the whole roster without it, as before", async () => {
		await background({});

		expect(state.started).toEqual(["hawk", "owl", "kite", "wren"]);
		expect((await kept())[0]).not.toHaveProperty("notAsked");
	});

	it("starts nobody when who names somebody only left out", async () => {
		await expect(
			background({
				only: ["hawk", "kite"],
				who: { owl: { thinkingLevel: "xhigh" } },
			}),
		).rejects.toThrow(/`only` leaves out "owl"/);
		expect(state.started).toEqual([]);
		expect(await kept()).toEqual([]);
	});

	it("starts nobody when who names two reviewers and changes nothing", async () => {
		// The call that paid for four.
		await expect(background({ who: { hawk: {}, kite: {} } })).rejects.toThrow(
			/`who` sets nothing for "hawk", "kite".*name the ones to ask in `only`/,
		);
		expect(state.started).toEqual([]);
	});
});

describe("a council with only of two", () => {
	it("asks two reviewers and says who was left out", async () => {
		const answer = await council({ only: ["owl", "wren"] });

		expect(state.asked.sort()).toEqual(["owl", "wren"]);
		expect(textOf(answer)).toContain(
			'asked only "owl", "wren", as `only` named; left out "hawk", "kite"',
		);
		expect((await kept())[0]?.notAsked).toEqual(["hawk", "kite"]);
	});

	it("asks those it names of a range that changes documents alone", async () => {
		const documents = {
			...(bound() as object),
			diffModel: async () => ({
				at: HEAD,
				files: [{ path: "README.md", status: "modified", hunks: [] }],
			}),
		} as never;

		await askCouncil(
			documents,
			change(),
			{ action: "council", only: ["owl", "wren"] },
			seat(),
			{ progress: () => undefined } as never,
		);

		expect(state.asked.sort()).toEqual(["owl", "wren"]);
	});

	it("refuses to ask again a reviewer the round left out, as one it never asked", async () => {
		await council({ only: ["owl", "wren"] });
		const [run] = await kept();
		state.asked = [];

		const answer = await retryOne(
			bound(),
			change(),
			{ action: "retry", participant: "hawk" },
			seat(),
			() => ({ progress: () => undefined }) as never,
		);

		expect(textOf(answer)).toContain(
			`Round ${run?.id} never asked "hawk". It asked owl, wren.`,
		);
		expect(state.asked).toEqual([]);
	});
});

describe("the roster a round with only reads", () => {
	it("is the named reviewers, with what who changes for one of them", async () => {
		const path = configure();

		const { roster, notAsked } = await rosterFromConfig(
			await loadPackageConfig(path),
			path,
			{ kite: { thinkingLevel: "xhigh" } },
			"reviewers",
			{},
			["kite", "hawk"],
		);

		expect(roster.reviewers).toEqual([
			{ id: "hawk" },
			{ id: "kite", thinkingLevel: "xhigh" },
		]);
		expect(notAsked).toEqual(["owl", "wren"]);
	});

	it("is refused when who names somebody only left out, saying both ways on", async () => {
		const path = configure();

		await expect(
			rosterFromConfig(
				await loadPackageConfig(path),
				path,
				{ owl: { thinkingLevel: "xhigh" } },
				"reviewers",
				{},
				["kite", "hawk"],
			),
		).rejects.toThrow(
			'This round\'s `only` leaves out "owl", so what `who` sets for ' +
				"them would change nothing. Name them in `only` too, or take " +
				"them out of `who`.",
		);
	});

	it("is refused for an id the roster lacks, naming the roster's ids", async () => {
		const path = configure();

		await expect(
			rosterFromConfig(
				await loadPackageConfig(path),
				path,
				undefined,
				"reviewers",
				{},
				["hawk", "falcon"],
			),
		).rejects.toThrow(
			'This roster has no reviewer called "falcon". Its reviewers are ' +
				'"hawk", "owl", "kite", "wren"',
		);
	});

	it("is refused when only names nobody", async () => {
		const path = configure();

		await expect(
			rosterFromConfig(
				await loadPackageConfig(path),
				path,
				undefined,
				"reviewers",
				{},
				[],
			),
		).rejects.toThrow("would leave no reviewer to ask");
	});

	it("counts those it asks against the most a round may ask", async () => {
		configure({ ...FOUR, maxReviewers: 2 });

		await expect(rosterOrThrow({}, "reviewers", seat())).rejects.toThrow(
			"would ask 4 reviewers and the most a round may ask is 2",
		);
		const { roster } = await rosterOrThrow(
			{ only: ["owl", "wren"] },
			"reviewers",
			seat(),
		);
		expect(roster.reviewers.map((one) => one.id)).toEqual(["owl", "wren"]);
	});
});

describe("only on an action that is no council or start", () => {
	it.each(["judge", "audit"])(
		"is refused on %s, which asks the judge as the roster has it",
		(action) => {
			expect(onlyRefused(action, ["hawk"])).toBe(
				`A round of action ${action} asks the roster's judge and no ` +
					"reviewer, so `only` would leave nobody out of it. Leave " +
					"`only` out: it names the reviewers a council or a start asks.",
			);
		},
	);

	it.each(["critique", "stack", "retry", "collect", "runs", "roster"])(
		"is refused on %s, which doesn't read it",
		(action) => {
			expect(onlyRefused(action, ["hawk"])).toBe(
				`Action ${action} reads no \`only\`, so every reviewer it asks ` +
					"would still be asked. Leave `only` out: it names the " +
					"reviewers a council or a start asks.",
			);
		},
	);

	it.each(["council", "start"])("is taken on %s", (action) => {
		expect(onlyRefused(action, ["hawk"])).toBeUndefined();
	});

	it("is nothing to refuse where a call names none", () => {
		expect(onlyRefused("judge", undefined)).toBeUndefined();
	});

	it("is refused by the tool before any judge is asked", async () => {
		let tool: ToolDefinition | undefined;
		registerAskTool({
			events: createEventBus(),
			on: () => undefined,
			registerTool: (definition: ToolDefinition) => {
				tool = definition;
			},
		} as unknown as ExtensionAPI);

		const answer = await tool?.execute(
			"call-1",
			{ action: "judge", change: CHANGE, only: ["hawk"] },
			undefined,
			undefined,
			{
				mode: "interactive",
				sessionManager: { getSessionId: () => "s1" },
			} as never,
		);

		expect(answer === undefined ? "" : textOf(answer)).toContain(
			"A round of action judge asks the roster's judge and no reviewer",
		);
		expect(state.asked).toEqual([]);
	});
});
