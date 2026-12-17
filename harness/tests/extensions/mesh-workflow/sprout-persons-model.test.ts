/**
 * A session's start says the models the person named in lines they
 * typed to it, read from its log and its models by the tool and never
 * from the call. A naming its own starter carried goes no further, and
 * a strict session, the kind that reads a stranger's text, says none.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	seatOf,
	sproutFrom,
} from "../../../extensions/mesh-workflow/tools/sprout.ts";
import { KEPT_SEED } from "../../../lib/internal/quest/sessions/kept-seed.ts";
import { sproutSeedFrom } from "../../../lib/internal/quest/sessions/sprout-seed.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { refusedModel } from "../../../lib/internal/session/asked-models.ts";
import type { Ran, RunProgram } from "../../../lib/mesh/sprout.ts";
import { AT_ITS_NODE, answering, STARTED, said } from "./support/sprout.ts";

/** When the person typed their line, as the log dates it. */
const TYPED_AT = "2026-12-14T04:19:46.000Z";

/** A log whose start handed no words, where the person then typed `text`. */
const typed = (text: string): unknown[] => [
	{
		type: "custom",
		customType: "session-start-handed",
		data: { files: false, later: [] },
	},
	{
		type: "message",
		timestamp: TYPED_AT,
		message: { role: "user", content: text },
	},
];

const OPUS = "anthropic/claude-opus-5-5";

/** A session on Opus that can run Gemini too, whose log holds `entries`. */
let sessions = 0;
const session = (entries: readonly unknown[]) => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	const id = `persons-model-${sessions}`;
	return {
		sessionManager: { getSessionId: () => id, getEntries: () => entries },
		model: { provider: "anthropic", id: "claude-opus-5-5" },
		modelRegistry: {
			getAvailable: () => [
				{ provider: "anthropic", id: "claude-opus-5-5" },
				{ provider: "google", id: "gemini-3-pro" },
			],
		},
	} as unknown as Parameters<typeof seatOf>[0];
};

const GEMINI = [{ model: "gemini", at: Date.parse(TYPED_AT) }];

const started: Ran = { code: 0, stdout: `${STARTED}\n`, stderr: "" };

/** The flag a start says the models under. */
const FLAG = "--persons-model=";

/**
 * A stand-in for a mycelium whose node takes the word, read as
 * mycelium's own reader reads it (mycelium/src/wire/persons_model.rs):
 * a list of one to eight, each a name in small letters and a whole
 * count of milliseconds and nothing beside, or nothing is started.
 * It keeps the seed that node would hand the session it starts.
 */
function nodeTaking(): { run: RunProgram; seeds: string[] } {
	const seeds: string[] = [];
	const name = /^[a-z0-9][a-z0-9._-]{0,63}$/u;
	const one = (entry: unknown): boolean => {
		if (!isRecord(entry)) return false;
		const { model, at, ...more } = entry;
		return (
			Object.keys(more).length === 0 &&
			typeof model === "string" &&
			name.test(model) &&
			Number.isSafeInteger(at) &&
			Number(at) >= 0
		);
	};
	return {
		seeds,
		run: async (_program, args) => {
			const word = args.find((arg) => arg.startsWith(FLAG));
			if (word === undefined) return started;
			const list: unknown = JSON.parse(word.slice(FLAG.length));
			const taken =
				Array.isArray(list) &&
				list.length >= 1 &&
				list.length <= 8 &&
				list.every(one);
			if (!taken) {
				const stderr =
					"`persons_model` on a sprout takes a list of one to eight";
				return { code: 1, stdout: "", stderr };
			}
			const words = args.at(-1);
			seeds.push(JSON.stringify({ v: 1, words, persons_model: list }));
			return started;
		},
	};
}

describe("a session asking a start", () => {
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	it("says a model the person named in a line typed to it, with when", async () => {
		const seat = await seatOf(
			session(typed("have gemini look at it too")),
			"call-1",
		);

		expect(seat.personsModel).toEqual(GEMINI);
	});

	it("says none where they named none", async () => {
		const seat = await seatOf(
			session(typed("review morgan's change")),
			"call-1",
		);

		expect(seat).not.toHaveProperty("personsModel");
	});

	// Its starter said the naming to it in its seed: one start and no
	// further, as its word that the person is behind it goes.
	it("says none that only its own starter said to it", async () => {
		const kept = {
			type: "custom",
			customType: KEPT_SEED,
			data: {
				session: `persons-model-${sessions + 1}`,
				seed: JSON.stringify({
					v: 1,
					words: "review it",
					persons_model: GEMINI,
				}),
			},
		};

		const seat = await seatOf(session([kept]), "call-1");

		expect(seat).not.toHaveProperty("personsModel");
	});

	it("says none from a strict session", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");

		const seat = await seatOf(
			session(typed("have gemini look at it too")),
			"call-1",
		);

		expect(seat).not.toHaveProperty("personsModel");
	});

	it("says what its seat holds to mycelium, whatever the call says", async () => {
		const { run, args } = answering(started);

		await sproutFrom({ words: "review it" }, "/", undefined, run, undefined, {
			...AT_ITS_NODE,
			personsModel: GEMINI,
		});

		expect(args[0]).toContain(`${FLAG}${JSON.stringify(GEMINI)}`);
	});

	it("says none from a seat that sits strict, whatever else it holds", async () => {
		const { run, args } = answering(started);

		await sproutFrom({ words: "review it" }, "/", undefined, run, undefined, {
			...AT_ITS_NODE,
			strict: true,
			personsModel: GEMINI,
		});

		expect(args[0]?.filter((word) => word.startsWith(FLAG))).toEqual([]);
	});

	// From the line they typed to the gate of the session it starts:
	// the tool's word is one a node's reader takes, and the seed that
	// node hands on is one the started session's gate reads.
	it("says them as a node takes them, into a seed the started session's gate reads", async () => {
		const node = nodeTaking();
		const seat = await seatOf(
			session(typed("have gemini look at it too")),
			"call-1",
		);

		const answer = await sproutFrom(
			{ words: "review it" },
			"/",
			undefined,
			node.run,
			undefined,
			seat,
		);

		expect(said(answer)).not.toContain("went unsaid");
		expect(node.seeds).toHaveLength(1);
		const handed = sproutSeedFrom(node.seeds[0])?.named ?? [];
		expect(handed).toEqual(GEMINI);
		expect(refusedModel("google/gemini-3-pro", OPUS, [], handed)).toBe(
			undefined,
		);
		expect(refusedModel("google/gemini-3-pro", OPUS, [], [])).not.toBe(
			undefined,
		);
	});

	it("tells the model where the naming never left", async () => {
		const refused: Ran = {
			code: 64,
			stdout: "",
			stderr: "\u2715 unexpected argument '--persons-model' found\n",
		};
		const rans: Ran[] = [];
		const run: RunProgram = async (_program, args) => {
			const ran = args.some((word) => word.startsWith(FLAG))
				? refused
				: started;
			rans.push(ran);
			return ran;
		};

		const answer = await sproutFrom(
			{ words: "review it", machine: "skiff" },
			"/",
			undefined,
			run,
			undefined,
			{ ...AT_ITS_NODE, personsModel: GEMINI },
		);

		expect(rans).toEqual([refused, started]);
		expect(said(answer)).toContain(
			"a model the person named to this session went unsaid",
		);
	});
});
