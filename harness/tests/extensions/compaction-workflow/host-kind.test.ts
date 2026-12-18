/**
 * The kind of work a summary names for a session started on a role:
 * which sessions are asked for the line, what becomes of it, and how
 * the kind is said once the compaction has landed.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
	DRIFT_ENTRY,
	isKindNamed,
	KIND_NAMED,
	KINDS_MEAN,
	type KindNamed,
	MOVE_UP_ENV,
	moveUpSwitch,
	ROLE_ENTRY,
} from "../../../lib/roles/index.ts";

const completeSimple = vi.fn();
vi.mock("@earendil-works/pi-ai/compat", () => ({ completeSimple }));

const { activate, compactEvent, context, replyEntry, sentPayload, userEntry } =
	await import("./host-fixtures.ts");

/** The entry a start on `role` left, on the model the session runs on. */
const started = (role: string, model = "anthropic/claude-opus-5-5:high") => ({
	type: "custom",
	id: "r1",
	customType: ROLE_ENTRY,
	data: { role, model, rank: 0, passed: [] },
});

/** The entry a move up left. */
const moved = {
	type: "custom",
	id: "m1",
	customType: DRIFT_ENTRY,
	data: { from: "find", to: "build", kind: "build" },
};

/** The model's reply to a summary's ask. */
const replies = (text: string) =>
	completeSimple.mockResolvedValue({
		stopReason: "stop",
		content: [{ type: "text", text }],
		usage: {},
	});

/** The paragraphs of the instruction the summary was asked with. */
function asked(): string[] {
	const [, conversation] = completeSimple.mock.calls.at(-1) ?? [];
	const closing = conversation.messages.at(-1);
	return (closing.content[0].text as string).split("\n\n");
}

/** Compact a session whose branch opens with `opening`, and answer what pi was handed. */
async function compacted(opening: object[]) {
	const session = activate();
	const ctx = context([...opening, userEntry, replyEntry]);
	await session.fire("before_provider_request", { payload: sentPayload }, ctx);
	const result = (await session.fire(
		"session_before_compact",
		compactEvent(),
		ctx,
	)) as
		| { compaction: { summary: string; details: { provider?: unknown } } }
		| undefined;
	return { ...session, ctx, compaction: result?.compaction };
}

describe("a summary of a session started on a role", () => {
	beforeEach(() => {
		completeSimple.mockReset();
	});

	it("is asked to end on the kind its work has been, in the kinds' own words", async () => {
		replies("## Goal\nMend the gate.\n\nKind of work: build");

		await compacted([started("find")]);

		expect(asked().slice(-2), "how the instruction ends").toEqual([
			`After the summary, on a last line of its own, name the kind the work since this conversation began has mostly been, judged by where its steps went and not by what the session was started for, as \`Kind of work: <kind>\`. The kinds: ${KINDS_MEAN}`,
			"Reply with the summary and that line only.",
		]);
	});

	it("keeps the kind beside the summary and the line out of it", async () => {
		replies("## Goal\nMend the gate.\n\nKind of work: build");

		const { compaction } = await compacted([started("find")]);

		expect(compaction?.summary, "the summary").toContain("Mend the gate.");
		expect(compaction?.summary, "the summary").not.toContain("Kind of work");
		expect(compaction?.details.provider, "what the provider kept").toEqual({
			kind: "build",
		});
	});

	it.each([
		["ends on no such line", "## Goal\nMend the gate."],
		["misspells its kind", "## Goal\nMend the gate.\n\nKind of work: biuld"],
		[
			"names a role no kind is",
			"## Goal\nMend the gate.\nKind of work: config",
		],
		["names two", "## Goal\nMend the gate.\nKind of work: build or study"],
	])(
		"keeps no kind of a summary that %s, and applies it all the same",
		async (_how, reply) => {
			replies(reply);

			const { compaction } = await compacted([started("find")]);

			expect(compaction?.summary, "the summary").toContain("Mend the gate.");
			expect(compaction?.summary, "the summary").not.toContain("Kind of work");
			expect(compaction?.details.provider, "what the provider kept").toBe(
				undefined,
			);
		},
	);

	it("has no summary in a reply that is its kind line alone", async () => {
		replies("Kind of work: build");

		const { compaction, entries } = await compacted([started("find")]);

		expect(compaction, "what pi was handed").toBeUndefined();
		expect(entries[0]?.[1], "why").toMatchObject({
			reason: "the summary was empty",
		});
	});
});

describe("a summary of a session nothing would move", () => {
	beforeEach(() => {
		completeSimple.mockReset();
	});

	it.each([
		["no start put on a role", []],
		["started on building", [started("build")]],
		["put on another model since its start", [started("find", "openai/astra")]],
		["moved up already", [started("find"), moved]],
	])(
		"is asked as it was before kinds, of a session %s",
		async (_which, opening) => {
			replies("## Goal\nMend the gate.");
			await compacted([started("find")]);
			const withKind = asked();
			completeSimple.mockClear();

			await compacted(opening);

			expect(asked(), "the instruction").toEqual([
				...withKind.slice(0, -2),
				"Reply with the summary only.",
			]);
		},
	);

	it.each([
		["its environment says off", () => vi.stubEnv(MOVE_UP_ENV, "off")],
		[
			"its machine's switch says off",
			() => {
				mkdirSync(dirname(moveUpSwitch()), { recursive: true });
				writeFileSync(moveUpSwitch(), "off\n");
			},
		],
	])(
		"is asked as it was before kinds where %s, though a start put it on a role",
		async (_which, turnOff) => {
			replies("## Goal\nMend the gate.");
			await compacted([started("find")]);
			const withKind = asked();
			completeSimple.mockClear();
			turnOff();

			try {
				await compacted([started("find")]);
			} finally {
				vi.unstubAllEnvs();
				rmSync(moveUpSwitch(), { force: true });
			}

			expect(asked(), "the instruction").toEqual([
				...withKind.slice(0, -2),
				"Reply with the summary only.",
			]);
		},
	);

	it("keeps a last line that reads as a kind, since it asked for none", async () => {
		replies("## Goal\nMend the gate.\n\nKind of work: build");

		const { compaction } = await compacted([]);

		expect(compaction?.summary, "the summary").toContain("Kind of work: build");
		expect(compaction?.details.provider, "what the provider kept").toBe(
			undefined,
		);
	});
});

describe("a compaction that has landed", () => {
	/** A landed compaction's entry, as `details` has it. */
	const landed = (details: object) => ({
		compactionEntry: { type: "compaction", id: "c1", details },
	});

	/** Land a compaction and answer what was said of a kind. */
	async function saidOf(details: object, moves: Promise<unknown>[] = []) {
		const session = activate();
		const said: KindNamed[] = [];
		session.events.on(KIND_NAMED, (data) => {
			if (!isKindNamed(data)) return;
			said.push(data);
			data.moves.push(...moves);
		});
		const ctx = context([userEntry, replyEntry]);
		await session.fire("session_compact", landed(details), ctx);
		return said.map(({ kind, role, compaction }) => ({
			kind,
			role,
			compaction,
		}));
	}

	it("says the kind its summary named, with the compaction that named it", async () => {
		const said = await saidOf({
			summariser: "conversation",
			provider: { kind: "study" },
		});

		expect(said, "what was said").toEqual([
			{ kind: "study", role: "build", compaction: "c1" },
		]);
	});

	it("waits for whoever moves the session before its handler ends", async () => {
		let done = false;
		const move = new Promise<void>((resolve) =>
			setTimeout(() => {
				done = true;
				resolve();
			}, 5),
		);

		await saidOf({ summariser: "conversation", provider: { kind: "build" } }, [
			move,
		]);

		expect(done, "the move finished first").toBe(true);
	});

	it.each([
		// The `pi` provider says the kind of a summary it wrote itself: said
		// here too, a session would be moved twice over.
		[
			"pi's own summariser wrote",
			{ summariser: "pi", provider: { kind: "build" } },
		],
		[
			"another provider wrote",
			{ summariser: "excerpts", provider: { kind: "build" } },
		],
		["named no kind", { summariser: "conversation" }],
		[
			"named a word no kind is",
			{
				summariser: "conversation",
				provider: { kind: "ponder" },
			},
		],
	])("says nothing of a summary that %s", async (_which, details) => {
		expect(await saidOf(details), "what was said").toEqual([]);
	});
});
