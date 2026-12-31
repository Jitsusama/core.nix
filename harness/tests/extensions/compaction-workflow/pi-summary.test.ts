/**
 * pi's summariser as a provider: on the spot only, priced uncached,
 * handed the combined focus and no file lists, since the host appends
 * those itself; and, of a session that may be moved up, asked through
 * that focus for the kind its work has been.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CompactionRequest } from "../../../lib/compaction/index.ts";
import { SPLIT_TURN_MARK } from "../../../lib/compaction/pi-kind.ts";
import {
	DRIFT_ENTRY,
	isKindNamed,
	KIND_NAMED,
	KINDS_MEAN,
	MOVE_UP_ENV,
	ROLE_ENTRY,
} from "../../../lib/roles/index.ts";
import { fakePi } from "../../support/fake-pi.ts";

const compact = vi.fn();
vi.mock("@earendil-works/pi-coding-agent", async (original) => ({
	...(await original<typeof import("@earendil-works/pi-coding-agent")>()),
	compact,
}));

const { KIND_LINE_ALONE, piSummaryProvider } = await import(
	"../../../extensions/compaction-workflow/pi-summary.ts"
);

/** A fake pi whose session thinks at high. */
const highPi = () =>
	fakePi({ getThinkingLevel: () => "high" } as Partial<ExtensionAPI>);

const pi = highPi();

/** A model the harness's own summariser can't ask. */
const model = {
	id: "m",
	provider: "other",
	api: "openai-responses",
	cost: { input: 4, output: 20, cacheRead: 0.4, cacheWrite: 5 },
};

/** The entry a start on `role` left, on the model the session runs on. */
const started = (role: string, on = "other/m:high") => ({
	type: "custom",
	id: "r1",
	customType: ROLE_ENTRY,
	data: { role, model: on, rank: 0, passed: [] },
});

/** The entry a move up left. */
const moved = {
	type: "custom",
	id: "m1",
	customType: DRIFT_ENTRY,
	data: { from: "find", to: "build", kind: "build" },
};

/** The ask a focus ends on where the summary is to name its kind. */
const ASKS = `After the summary, on a last line of its own, name the kind the work in the messages above has mostly been, judged by where its steps went and not by what the session was started for or what an earlier summary carries, as \`Kind of work: <kind>\`. The kinds: ${KINDS_MEAN}`;

/** A message pi prepared for its summariser. */
const message = { role: "user", content: "go", timestamp: 1 };

function request(
	overrides: Partial<CompactionRequest> = {},
): CompactionRequest {
	const ctx = {
		model,
		modelRegistry: {
			getApiKeyAndHeaders: async () => ({
				ok: true,
				apiKey: "k",
				headers: { kept: "yes", dropped: null },
			}),
		},
		sessionManager: { getSessionId: () => "s1" },
	} as unknown as ExtensionContext;
	return {
		timing: "on the spot",
		reason: "threshold",
		ctx,
		branch: [],
		coveredLeafId: "a1",
		preparation: {
			firstKeptEntryId: "u1",
			messagesToSummarize: [],
			turnPrefixMessages: [],
			isSplitTurn: false,
			tokensBefore: 300_000,
			fileOps: {
				read: new Set(["a.ts"]),
				edited: new Set(),
				written: new Set(),
			},
			settings: {
				enabled: true,
				reserveTokens: 64_000,
				keepRecentTokens: 20_000,
			},
		},
		hasPreviousSummary: false,
		focus: { requested: "the layer", contributed: ["the tree"] },
		contextTokens: 300_000,
		expectedOutputTokens: 10_000,
		maxSummaryTokens: 51_200,
		...overrides,
	};
}

describe("pi's summariser as a provider", () => {
	// Braced: a function handed back from beforeEach runs as teardown.
	beforeEach(() => {
		compact.mockReset();
	});

	it("declines to write ahead, since it needs the compaction's preparation", () => {
		expect(
			piSummaryProvider(pi).assess(request({ timing: "ahead" })),
		).toMatchObject({
			ok: false,
		});
	});

	it("prices reading the whole context uncached, and the output", () => {
		expect(piSummaryProvider(pi).assess(request())).toEqual({
			ok: true,
			dollars: 1.4,
		});
	});

	it("writes with the combined focus and no file lists of its own", async () => {
		compact.mockResolvedValue({ summary: "## Goal", usage: { output: 900 } });
		const written = await piSummaryProvider(pi).write(
			request(),
			new AbortController().signal,
		);

		expect(written).toEqual({
			ok: true,
			text: "## Goal",
			usage: { output: 900 },
		});
		const [preparation, , apiKey, headers, focus, , thinking] =
			compact.mock.calls[0] ?? [];
		expect(preparation.fileOps.read.size).toBe(0);
		expect(preparation.firstKeptEntryId).toBe("u1");
		expect(apiKey).toBe("k");
		expect(headers).toEqual({ kept: "yes" });
		expect(focus).toBe("the layer\n\nthe tree");
		expect(thinking).toBe("high");
	});

	it("streams through the model registry, which knows extension APIs", async () => {
		compact.mockResolvedValue({ summary: "s", usage: {} });
		const streamSimple = vi.fn().mockReturnValue("stream");
		const base = request();
		Object.assign(base.ctx.modelRegistry, { streamSimple });
		await piSummaryProvider(pi).write(base, new AbortController().signal);

		const streamFn = compact.mock.calls[0]?.[7];
		expect(streamFn(model, "context", "options")).toBe("stream");
		expect(streamSimple).toHaveBeenCalledWith(model, "context", "options");
	});

	it("answers a failure rather than rejecting when pi's summariser throws", async () => {
		compact.mockRejectedValue(new Error("summarization failed"));
		expect(
			await piSummaryProvider(pi).write(
				request(),
				new AbortController().signal,
			),
		).toEqual({ ok: false, reason: "summarization failed" });
	});
});

/** The focus pi's summariser was last handed. */
const focusHanded = () => compact.mock.calls.at(-1)?.[4];

/** Write the summary of a session whose log is `branch`, pi replying `summary`. */
async function written(
	branch: object[],
	summary: string,
	overrides: Partial<CompactionRequest> = {},
) {
	compact.mockResolvedValue({ summary, usage: { output: 900 } });
	return piSummaryProvider(pi).write(
		request({ branch: branch as CompactionRequest["branch"], ...overrides }),
		new AbortController().signal,
	);
}

/**
 * A request whose kept messages open mid-turn, so pi writes two
 * parts: one of `history` and one of the turn's `opening`.
 */
function split(
	history: unknown[],
	opening: unknown[] = [message],
): Partial<CompactionRequest> {
	const { preparation } = request();
	if (!preparation) throw new Error("the request holds no preparation");
	return {
		preparation: {
			...preparation,
			isSplitTurn: true,
			messagesToSummarize: history,
			turnPrefixMessages: opening,
		} as CompactionRequest["preparation"],
	};
}

describe("pi's summary of a session started on a role", () => {
	beforeEach(() => {
		compact.mockReset();
	});

	it("is asked, after its focus, for the kind its work has been", async () => {
		await written([started("find")], "## Goal\n\nKind of work: build");

		expect(focusHanded(), "the focus").toBe(`the layer\n\nthe tree\n\n${ASKS}`);
	});

	it("keeps the kind beside the summary and the line out of it", async () => {
		expect(
			await written(
				[started("find")],
				"## Goal\nMend the gate.\n\nKind of work: build",
			),
			"what it wrote",
		).toEqual({
			ok: true,
			text: "## Goal\nMend the gate.",
			usage: { output: 900 },
			details: { kind: "build" },
		});
	});

	/** pi's merge of a summary of the history and one of the opening. */
	const merged = (history: string, opening: string) =>
		`${history}${SPLIT_TURN_MARK}${opening}`;

	// Each part of a summary pi merges ends on a line, and the stretch's
	// is the one of the part that summarised more of its messages.
	it("keeps the kind the history's part named, where it summarised as many", async () => {
		expect(
			await written(
				[started("find")],
				merged(
					"## Goal\nMend it.\n\nKind of work: build",
					"Say why.\n\nKind of work: report",
				),
				split([message]),
			),
			"what it wrote",
		).toMatchObject({
			text: merged("## Goal\nMend it.", "Say why."),
			details: { kind: "build" },
		});
	});

	it("keeps the kind the opening's part named, where it summarised more", async () => {
		expect(
			await written(
				[started("find")],
				merged(
					"## Goal\nWatch it.\n\nKind of work: watch",
					"Mend it.\n\nKind of work: build",
				),
				split([message], [message, message]),
			),
			"what it wrote",
		).toMatchObject({
			text: merged("## Goal\nWatch it.", "Mend it."),
			details: { kind: "build" },
		});
	});

	it("keeps the kind the opening's part named where pi summarised no history", async () => {
		expect(
			await written(
				[started("find")],
				`No prior history.${SPLIT_TURN_MARK}Say why.\n\nKind of work: build`,
				split([]),
			),
			"what it wrote",
		).toMatchObject({
			text: `No prior history.${SPLIT_TURN_MARK}Say why.`,
			details: { kind: "build" },
		});
	});

	// pi writes one part where a split turn has no opening to summarise,
	// and the summary before, which it carries, may hold a mark of its
	// own: read as two parts, the line would fall in the wrong one.
	it("reads one part where a split turn has no opening", async () => {
		const carried = `## Goal\nMend it.${SPLIT_TURN_MARK}An earlier opening.`;

		expect(
			await written(
				[started("find")],
				`${carried}\n\nKind of work: build`,
				split([message], []),
			),
			"what it wrote",
		).toMatchObject({ text: carried, details: { kind: "build" } });
	});

	it.each([
		["ends on no such line", "## Goal\nMend the gate."],
		["misspells its kind", "## Goal\nMend the gate.\n\nKind of work: biuld"],
		[
			"names a role no kind is",
			"## Goal\nMend the gate.\nKind of work: config",
		],
	])(
		"keeps no kind of a summary that %s, and writes it all the same",
		async (_how, summary) => {
			expect(
				await written([started("find")], summary),
				"what it wrote",
			).toEqual({
				ok: true,
				text: "## Goal\nMend the gate.",
				usage: { output: 900 },
			});
		},
	);

	it.each([
		["is its kind line alone", "Kind of work: build", {}],
		[
			"has a part that is its kind line alone",
			merged("## Goal\nMend it.\n\nKind of work: build", "Kind of work: build"),
			split([message]),
		],
	])("refuses, saying why, a reply that %s", async (_how, reply, cut) => {
		expect(
			await written([started("find")], reply, cut),
			"what it wrote",
		).toEqual({ ok: false, reason: KIND_LINE_ALONE });
	});
});

describe("pi's summary of a session nothing would move", () => {
	beforeEach(() => {
		compact.mockReset();
	});

	it.each([
		["no start put on a role", []],
		["started on building", [started("build")]],
		["put on another model since its start", [started("find", "other/n:high")]],
		["moved up already", [started("find"), moved]],
	])(
		"is asked with its focus alone, of a session %s",
		async (_which, branch) => {
			await written(branch, "## Goal");

			expect(focusHanded(), "the focus").toBe("the layer\n\nthe tree");
		},
	);

	// The harness's own summariser declines such a session for a while,
	// as when its cache has expired: pi's way of asking was measured on
	// no model of that API, so the next compaction asks in its place.
	it("is asked with its focus alone, of a session on a model the harness's own summariser asks", async () => {
		const ctx = {
			...request().ctx,
			model: { ...model, api: "anthropic-messages" },
		} as unknown as ExtensionContext;

		await written([started("find")], "## Goal", { ctx });

		expect(focusHanded(), "the focus").toBe("the layer\n\nthe tree");
	});

	it("is asked with its focus alone where the move up is off", async () => {
		vi.stubEnv(MOVE_UP_ENV, "off");

		try {
			await written([started("find")], "## Goal");
		} finally {
			vi.unstubAllEnvs();
		}

		expect(focusHanded(), "the focus").toBe("the layer\n\nthe tree");
	});

	it("keeps a last line that reads as a kind, since it asked for none", async () => {
		expect(
			await written([], "## Goal\n\nKind of work: build"),
			"what it wrote",
		).toEqual({
			ok: true,
			text: "## Goal\n\nKind of work: build",
			usage: { output: 900 },
		});
	});
});

describe("a compaction pi's summariser wrote, once it has landed", () => {
	/** Land a compaction whose entry holds `details`, and answer the kinds said. */
	async function saidOf(details: object) {
		const api = highPi();
		piSummaryProvider(api);
		const entry = { type: "compaction", id: "c1", details };
		for (const handler of api.recorded.handlers.get("session_compact") ?? [])
			await handler({ compactionEntry: entry }, {});
		return api.recorded.emitted.flatMap(([channel, data]) =>
			channel === KIND_NAMED && isKindNamed(data)
				? [{ kind: data.kind, role: data.role, compaction: data.compaction }]
				: [],
		);
	}

	it("says the kind its summary named, with the compaction that named it", async () => {
		expect(
			await saidOf({ summariser: "pi", provider: { kind: "study" } }),
			"what was said",
		).toEqual([{ kind: "study", role: "build", compaction: "c1" }]);
	});

	it.each([
		[
			"another provider wrote",
			{ summariser: "conversation", provider: { kind: "build" } },
		],
		["named no kind", { summariser: "pi" }],
	])("says nothing of a summary that %s", async (_which, details) => {
		expect(await saidOf(details), "what was said").toEqual([]);
	});
});
