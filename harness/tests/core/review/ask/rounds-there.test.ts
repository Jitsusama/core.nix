/**
 * The ledgers a machine holds that answer a change's page, as the
 * machine asked finds them and as the machine that asked reads them.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	ANSWER_MOST_BYTES,
	answered,
	heldHere,
	ledgersOf,
	programAsked,
	wordFor,
} from "../../../../lib/core/review/ask/rounds-there.ts";
import {
	type ChangeRef,
	createRunStore,
} from "../../../../lib/core/review/index.ts";
import { councilHeld, rangeOf } from "./support/council-held.ts";

const PAGE = "https://github.com/example/tools/pull/7";
const HEAD = "a".repeat(40);
const OTHER = "b".repeat(40);

function hosted(repo: string, id: string): ChangeRef {
	return {
		provider: "github",
		repo: { key: `github:${repo}` },
		id,
		label: `${repo}#${id}`,
	};
}

const range = (ends: string) => rangeOf("github:example/tools", ends);

const councilOn = (runs: string, change: ChangeRef, witness = HEAD) =>
	councilHeld(runs, change, witness);

describe("the word that asks a machine of a change", () => {
	it("is the page, with the head commit under it where known", () => {
		expect(wordFor(PAGE)).toBe(PAGE);
		expect(wordFor(`${PAGE}/`, HEAD)).toBe(`${PAGE}/commits/${HEAD}`);
		expect(wordFor(PAGE, "topic"), "a name is no commit").toBe(PAGE);
	});
});

describe("what the act's program is asked", () => {
	it("is its one word, an https address", () => {
		expect(programAsked([PAGE])).toEqual({ page: PAGE, of: [] });
		expect(programAsked([]), "no word").toBeUndefined();
		expect(
			programAsked(["http://github.com/example/tools/pull/7"]),
		).toBeUndefined();
		expect(programAsked(["example/tools#7"])).toBeUndefined();
		expect(programAsked([PAGE, PAGE]), "two words").toBeUndefined();
	});

	it("takes before its word the repositories it answers for", () => {
		const of = ["github:example/", "forge:example/tools"];

		const words = of.flatMap((one) => ["--of", one]);

		expect(programAsked([...words, PAGE])).toEqual({ page: PAGE, of });
		expect(
			programAsked(["--over", "x", PAGE]),
			"an unknown word",
		).toBeUndefined();
		expect(programAsked(["--of", "", PAGE]), "an empty one").toBeUndefined();
		expect(programAsked(["--of", PAGE]), "one with no word").toBeUndefined();
	});
});

describe("the ledgers a machine holds that answer a word", () => {
	let runs: string;
	const labels = async (word: string) =>
		(await heldHere(runs, word)).map((one) => one.change.label);

	beforeEach(() => {
		runs = mkdtempSync(join(tmpdir(), "rounds-there-"));
	});

	afterEach(() => {
		rmSync(runs, { recursive: true, force: true });
	});

	it("finds the change's ledger, whole as written", async () => {
		const change = hosted("example/tools", "7");
		await councilOn(runs, change);

		const held = await heldHere(runs, PAGE);

		expect(JSON.parse(answered(held))).toEqual([
			{ change, runs: await createRunStore(runs).readOn(change) },
		]);
	});

	it("finds a range's ledger whose round read the commit asked of", async () => {
		await councilOn(runs, range(`main..${HEAD}`));
		await councilOn(runs, range(`main..${OTHER}`), OTHER);

		expect(await labels(PAGE), "a page alone names no range").toEqual([]);
		expect(await labels(wordFor(PAGE, HEAD))).toEqual([`main..${HEAD}`]);
	});

	it("passes over another repository's change of the same number", async () => {
		await councilOn(runs, hosted("example/other", "7"), OTHER);

		expect(await labels(wordFor(PAGE, HEAD))).toEqual([]);
	});

	it("answers only for the repositories it is held to, whatever the word names", async () => {
		const keys = async (...of: string[]) =>
			(await heldHere(runs, wordFor(PAGE, HEAD), of)).map(
				(one) => one.change.repo.key,
			);
		await councilOn(runs, hosted("example/tools", "7"));
		await councilOn(runs, {
			...hosted("example/tools", "7"),
			provider: "forge",
			repo: { key: "forge:example/tools" },
		});
		await councilOn(
			runs,
			rangeOf("github:example/tools-kept", `main..${HEAD}`),
		);

		expect(await keys(), "held to none, it answers for any").toEqual([
			"forge:example/tools",
			"github:example/tools",
			"github:example/tools-kept",
		]);
		expect(await keys("github:example/tools"), "a key is whole").toEqual([
			"github:example/tools",
		]);
		expect(await keys("github:example/"), "a start ends in / or :").toEqual([
			"github:example/tools",
			"github:example/tools-kept",
		]);
		expect(await keys("forge:", "github:Example/")).toEqual([
			"forge:example/tools",
		]);
		expect(await keys("elsewhere:")).toEqual([]);
	});

	it("passes over a change whose number only ends the same", async () => {
		await councilOn(runs, hosted("example/tools", "17"), OTHER);

		expect(await labels(PAGE)).toEqual([]);
	});

	it("passes over a torn file beside the change's ledger", async () => {
		writeFileSync(join(runs, "a_torn_7.json"), "{ not json");
		await councilOn(runs, hosted("example/tools", "7"));

		expect(await labels(PAGE)).toEqual(["example/tools#7"]);
	});

	it("holds none where the folder is gone, or the word is no address", async () => {
		expect(await heldHere(join(runs, "gone"), PAGE)).toEqual([]);
		expect(await heldHere(runs, "example/tools#7")).toEqual([]);
		expect(answered([]), "and none is said as nothing").toBe("");
	});
});

describe("an answer read as the ledgers of the change asked of", () => {
	const ledger = (change: ChangeRef, witness = OTHER) => ({
		change,
		runs: [{ id: "council-1", witness }],
	});
	const answer = (...ledgers: unknown[]) => JSON.stringify(ledgers);

	it("takes the ledger of the change the page names, in any case", () => {
		const read = ledgersOf(answer(ledger(hosted("Example/Tools", "7"))), PAGE);

		expect(read.ledgers.map((one) => one.change.label)).toEqual([
			"Example/Tools#7",
		]);
		expect(read.refused).toEqual([]);
	});

	it("takes a range's ledger whose round read the commit asked of", () => {
		const read = ledgersOf(
			answer(ledger(range("main..topic"), HEAD), ledger(range("main..other"))),
			wordFor(PAGE, HEAD),
		);

		expect(read.ledgers.map((one) => one.change.label)).toEqual([
			"main..topic",
		]);
		expect(read.refused).toEqual([
			"its ledger of main..other is not of the change asked of",
		]);
	});

	it("refuses another change's ledger, naming it", () => {
		expect(
			ledgersOf(answer(ledger(hosted("example/tools", "8"))), PAGE),
		).toEqual({
			ledgers: [],
			refused: ["its ledger of example/tools#8 is not of the change asked of"],
		});
	});

	it("refuses what is no ledger", () => {
		expect(ledgersOf("mycelium: no", PAGE).refused).toEqual(["it is no JSON"]);
		expect(ledgersOf('{"runs":[]}', PAGE).refused).toEqual([
			"it is no list of at most 8 ledgers",
		]);
		expect(
			ledgersOf(answer({ change: hosted("example/tools", "7") }), PAGE).refused,
			"a ledger holds its runs",
		).toEqual(["one of it is no ledger of a change"]);
	});

	it("refuses an answer past the most one may be", () => {
		const long = answer({
			change: hosted("example/tools", "7"),
			runs: ["x".repeat(ANSWER_MOST_BYTES)],
		});

		expect(ledgersOf(long, PAGE).refused).toEqual([
			`it is more than ${ANSWER_MOST_BYTES} bytes`,
		]);
	});
});
