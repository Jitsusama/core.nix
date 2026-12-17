/**
 * What an arrival says of where and under what its session starts:
 * which words `--say` takes, and what each says of a done file.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivedSays,
	lastSaid,
	saysAsked,
} from "../../../../lib/internal/carry/arrived-says.ts";
import {
	type Handover,
	writeHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-says-where";
const QUEST = "QEST-20261217-SAYS02";

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A machine holding the done file of a session that kept `fence`, and
 * stood in the tree at `within` where one is named.
 */
function arrivedWith(fence?: Handover["fence"], within?: string) {
	const home = folder(made, "osprey");
	const scratch = join(home, "scratch", QUEST);
	const handover = join(scratch, "handover", "kestrel");
	mkdirSync(handover, { recursive: true });
	const tree = {
		path: within ?? "~/src/app",
		origin: "git@example.test:app.git",
		branch: "topic",
		head: "0".repeat(40),
		needs: [],
	};
	writeHandover(handover, {
		session: SESSION,
		quest: QUEST,
		cwd: within ?? "~",
		trees: [tree],
		sessionFile: `${SESSION}.jsonl`,
		...(fence === undefined ? {} : { fence }),
	});
	return { handover, session: SESSION, home, scratch };
}

/** Streams that keep what an arrival said last, and take it at once. */
function heard() {
	const out: string[] = [];
	const err: string[] = [];
	const to = {
		stdout: {
			write(text: string, taken: () => void) {
				out.push(text);
				taken();
			},
		},
		stderr: { write: (text: string) => err.push(text) },
	};
	return { out, err, to };
}

describe("the words --say takes", () => {
	it("are none where it wasn't given, whatever the verb", () => {
		expect(saysAsked(undefined, "arrive")).toEqual([]);
		expect(saysAsked(undefined, "settle")).toEqual([]);
		expect(saysAsked(undefined, undefined)).toEqual([]);
	});

	it("are the ones asked of arrive, in the order asked", () => {
		expect(saysAsked(["where,fence"], "arrive")).toEqual(["where", "fence"]);
		expect(saysAsked(["fence,where"], "arrive")).toEqual(["fence", "where"]);
		expect(saysAsked(["fence"], "arrive")).toEqual(["fence"]);
	});

	it.each([
		["a word that is none of them", ["where,room"], "arrive"],
		["a word twice", ["fence,fence"], "arrive"],
		["no word", [""], "arrive"],
		["a word with a space beside it", ["where, fence"], "arrive"],
		["the flag given twice", ["where", "fence"], "arrive"],
		["the flag given and nothing in it", [], "arrive"],
		["a verb that is no arrival", ["where"], "where"],
		["a hypha as the verb, as a carry is asked", ["where"], QUEST],
		["no verb at all", ["where"], undefined],
	])("are refused for %s", (_what, say, verb) => {
		expect(saysAsked(say, verb)).toBeUndefined();
	});
});

describe("what an arrived session's word says", () => {
	it("is the scratch for where, when no tree it brought holds its folder", () => {
		const at = arrivedWith();

		expect(arrivedSays("where", at)).toBe(at.scratch);
	});

	it.each([
		["strict", "strict"],
		["fence", "fence"],
		["none", "off"],
	] as const)(
		"is what PI_SANDBOX takes for a session that ran under %s",
		(kind, asking) => {
			expect(arrivedSays("fence", arrivedWith(kind))).toBe(asking);
		},
	);

	it("is empty for the fence of a carry that kept none", () => {
		expect(arrivedSays("fence", arrivedWith())).toBe("");
	});

	it("is nothing where no done file names the session", () => {
		const at = { ...arrivedWith(), session: "01a19111-never-carried" };

		expect(arrivedSays("where", at)).toBeUndefined();
		expect(arrivedSays("fence", at)).toBeUndefined();
	});
});

describe("the lines an arrival says last", () => {
	it("are one for each word, in their order, each ended", async () => {
		const at = arrivedWith("strict");
		const { out, err, to } = heard();

		const ended = await lastSaid(["fence", "where"], at, to);

		expect(ended).toBe(0);
		expect(out.join("")).toBe(`strict\n${at.scratch}\n`);
		expect(err).toEqual([]);
	});

	it("hold an empty line for a fence no carry kept, so the count stands", async () => {
		const at = arrivedWith();
		const { out, to } = heard();

		const ended = await lastSaid(["where", "fence"], at, to);

		expect(ended).toBe(0);
		expect(out.join("")).toBe(`${at.scratch}\n\n`);
	});

	it("end 0 only once the lines are taken", async () => {
		const at = arrivedWith();
		const takes: (() => void)[] = [];
		const slow = {
			stdout: {
				write: (_text: string, taken: () => void) => takes.push(taken),
			},
			stderr: { write: () => undefined },
		};
		let ended: number | undefined;

		const saying = lastSaid(["where"], at, slow).then((code) => {
			ended = code;
		});
		await Promise.resolve();

		expect(ended, "a write not yet taken ends nothing").toBeUndefined();
		for (const taken of takes) taken();
		await saying;
		expect(ended).toBe(0);
	});

	it("are none, ending 1 with why, where no done file names the session", async () => {
		const at = { ...arrivedWith("fence"), session: "01a19111-none" };
		const { out, err, to } = heard();

		const ended = await lastSaid(["where", "fence"], at, to);

		expect(ended).toBe(1);
		expect(out, "a launcher reads no word of a run that ended 1").toEqual([]);
		expect(err.map((line) => JSON.parse(line))).toEqual([
			{
				kind: "failed",
				why: `The arrival came whole, but what --say asked can't be said of session 01a19111-none in a line each: no done file in ${at.handover} names it, or the folder it starts in has a line's end in its name. Ask pi-carry where and pi-carry fence in its place.`,
			},
		]);
	});

	it.each([
		["a line feed", "~/src/app\n/etc"],
		["a carriage return", "~/src/app\r"],
	])(
		"are none, ending 1, where the folder it starts in holds %s",
		async (_what, within) => {
			const at = arrivedWith("strict", within);
			const { out, err, to } = heard();

			const ended = await lastSaid(["fence", "where"], at, to);

			expect(arrivedSays("where", at), "the folder is its tree's").toContain(
				"src/app",
			);
			expect(ended).toBe(1);
			expect(out, "not even the fence, which it could say").toEqual([]);
			expect(err).toHaveLength(1);
		},
	);

	it("are nothing, ending 0, where no word was asked", async () => {
		const { out, err, to } = heard();

		const ended = await lastSaid([], arrivedWith(), to);

		expect(ended).toBe(0);
		expect([out, err]).toEqual([[], []]);
	});
});
