/**
 * What an arrival says of where and under what its session starts:
 * which words `--say` takes, and what each says of a done file.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivedSays,
	saidLast,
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

/** A machine holding the done file of a session that kept `fence`. */
function arrivedWith(fence?: Handover["fence"]) {
	const home = folder(made, "osprey");
	const scratch = join(home, "scratch", QUEST);
	const handover = join(scratch, "handover", "kestrel");
	mkdirSync(handover, { recursive: true });
	writeHandover(handover, {
		session: SESSION,
		quest: QUEST,
		cwd: "~",
		trees: [],
		sessionFile: `${SESSION}.jsonl`,
		...(fence === undefined ? {} : { fence }),
	});
	return { handover, session: SESSION, home, scratch };
}

describe("the words --say takes", () => {
	it("are none where it wasn't given, whatever the verb", () => {
		expect(saysAsked(undefined, "arrive")).toEqual([]);
		expect(saysAsked(undefined, "settle")).toEqual([]);
		expect(saysAsked(undefined, undefined)).toEqual([]);
	});

	it("are the ones asked of arrive, in the order asked", () => {
		expect(saysAsked("where,fence", "arrive")).toEqual(["where", "fence"]);
		expect(saysAsked("fence,where", "arrive")).toEqual(["fence", "where"]);
		expect(saysAsked("fence", "arrive")).toEqual(["fence"]);
	});

	it.each([
		["a word that is none of them", "where,room", "arrive"],
		["a word twice", "fence,fence", "arrive"],
		["no word", "", "arrive"],
		["a word with a space beside it", "where, fence", "arrive"],
		["a verb that is no arrival", "where", "where"],
		["no verb, as a carry is asked", "where", undefined],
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
	it("are one for each word, in their order, each ended", () => {
		const at = arrivedWith("strict");

		expect(saidLast(["fence", "where"], at)).toBe(`strict\n${at.scratch}\n`);
	});

	it("hold an empty line for a word that says nothing, so the count stands", () => {
		const at = arrivedWith();

		expect(saidLast(["where", "fence"], at)).toBe(`${at.scratch}\n\n`);
		expect(
			saidLast(["where", "fence"], { ...at, session: "01a19111-none" }),
		).toBe("\n\n");
	});

	it("are nothing where no word was asked", () => {
		expect(saidLast([], arrivedWith())).toBe("");
	});
});
