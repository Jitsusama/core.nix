/**
 * A sprout names the id its session makes its hypha under, where its
 * asker minted one, and its answer says where that id never went.
 *
 * The person, 9 December 2026: "please give me the cell id of the
 * cell created so i can follow along". A cell's address is its
 * hypha's tag, so an asker that mints the id can say the address as
 * it asks, but only where the id reached the session: a node from
 * before the key is asked once more without it, which mycelium says
 * as it asks, and a mycelium from before the flag refuses it unasked.
 */

import { describe, expect, it } from "vitest";
import { sproutSeedFrom } from "../../../lib/internal/quest/sessions/sprout-seed.ts";
import { type Ran, sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import { seedReaches } from "../../../lib/mesh/sprout-left-out.ts";
import { inTurn, STARTED } from "./support/sprout.ts";

const ID = "QEST-20261217-0SPREY";

/** A sprout whose asker minted the id its hypha is made under. */
const MINTED = { words: "brew tea", madeAs: ID };

const started: Ran = { code: 0, stdout: `${STARTED}\n`, stderr: "" };

/**
 * How a mycelium from before the flag refused it, by the bytes one
 * wrote on 17 December 2026: its own mark and code, and a tip naming
 * the flag it does take.
 */
const drawn: Ran = {
	code: 64,
	stdout: "",
	stderr:
		"\u2715 unexpected argument '--quest-as' found tip: a similar argument exists: '--quest'\n  try  mycelium sprout --help\n",
};

/** How clap's bare refusal says the same. */
const bare: Ran = {
	code: 2,
	stdout: "",
	stderr:
		"error: unexpected argument '--quest-as' found\n\nUsage: mycelium sprout [OPTIONS] [WORDS]...\n",
};

/** What mycelium says as it asks a node from before the key once more. */
const NODE_BEFORE =
	"mycelium sprout: the node here is from before a sprout said the id its hypha is made under, so it is asked once more without it: its session makes that hypha under an id of its own\n";

/** Whether each run was asked with the id. */
const named = (asked: readonly { args: readonly string[] }[]): boolean[] =>
	asked.map((one) => one.args.includes(`--quest-as=${ID}`));

describe("the id a sprout names for its session's hypha", () => {
	it("goes as a flag of its own, after the start's name and ahead of its needs", () => {
		expect(
			sproutArguments({
				...MINTED,
				once: "sprout-17-4bca",
				needs: ["cloud"],
				behind: true,
			}),
		).toEqual([
			"sprout",
			"-o",
			"json",
			"--once=sprout-17-4bca",
			`--quest-as=${ID}`,
			"--need=cloud",
			"--behind",
			"--",
			"brew tea",
		]);
	});

	it("is left out where its asker minted none", () => {
		expect(sproutArguments({ words: "brew tea" }).join(" ")).not.toMatch(
			/--quest-as/u,
		);
	});

	it("is said to have gone where mycelium and its node took it", async () => {
		const { run, asked } = inTurn([started]);

		const answer = await sprout(MINTED, "/", run);

		expect(answer).toMatchObject({ ok: true });
		expect(answer).not.toHaveProperty("madeAsUnsaid");
		expect(named(asked)).toEqual([true]);
	});

	it("is said to have gone nowhere where mycelium asked its node once more without it", async () => {
		const { run, asked } = inTurn([{ ...started, stderr: NODE_BEFORE }]);

		const answer = await sprout(MINTED, "/", run);

		expect(answer).toMatchObject({ ok: true, madeAsUnsaid: true });
		expect(asked, "mycelium asks again itself").toHaveLength(1);
	});

	it.each([
		["as mycelium draws it", drawn],
		["as clap says it bare", bare],
	])(
		"is asked again without, where this machine's mycelium refuses the flag %s",
		async (_how, refusal) => {
			const { run, asked } = inTurn([refusal, started]);

			const answer = await sprout(MINTED, "/", run);

			expect(answer).toMatchObject({ ok: true, madeAsUnsaid: true });
			expect(named(asked)).toEqual([true, false]);
			expect(asked[1]?.args.at(-1)).toBe("brew tea");
		},
	);

	it("is asked again without each word a mycelium from before both refuses", async () => {
		const { run, asked } = inTurn([
			drawn,
			{
				code: 64,
				stdout: "",
				stderr: "\u2715 unexpected argument '--behind' found\n",
			},
			started,
		]);

		const answer = await sprout({ ...MINTED, behind: true }, "/", run);

		expect(answer).toMatchObject({
			ok: true,
			madeAsUnsaid: true,
			behindUnsaid: true,
		});
		expect(named(asked)).toEqual([true, false, false]);
		expect(asked.map((one) => one.args.includes("--behind"))).toEqual([
			true,
			true,
			false,
		]);
	});

	it("says nothing of where the id went of a sprout that named none", async () => {
		const { run } = inTurn([{ ...started, stderr: NODE_BEFORE }]);

		const answer = await sprout({ words: "brew tea" }, "/", run);

		expect(answer).toMatchObject({ ok: true });
		expect(answer).not.toHaveProperty("madeAsUnsaid");
	});

	it("goes after the cell that asks, which an older mycelium refuses first", () => {
		const args = sproutArguments({ ...MINTED, asker: "42P0R4" });

		expect(args.indexOf("--asker=42P0R4")).toBeGreaterThan(0);
		expect(args.indexOf(`--quest-as=${ID}`)).toBeGreaterThan(
			args.indexOf("--asker=42P0R4"),
		);
	});

	it("is asked again without each word whichever the parser refuses first", async () => {
		const { run, asked } = inTurn([
			{
				code: 64,
				stdout: "",
				stderr: "\u2715 unexpected argument '--behind' found\n",
			},
			drawn,
			started,
		]);

		const answer = await sprout({ ...MINTED, behind: true }, "/", run);

		expect(answer).toMatchObject({
			ok: true,
			madeAsUnsaid: true,
			behindUnsaid: true,
		});
		expect(named(asked)).toEqual([true, true, false]);
	});

	// A start names no id for words whose seed never reaches its
	// session: a node leaves out the seed of words past the most it
	// hands on, which is the most a session's reader takes, and the
	// reader drops a link past the longest it reads. Each row says
	// whether the start names an id, then whether the reader keeps
	// one, and no row names one the reader drops.
	it.each([
		[
			"a cell's brief, past what a node once handed on",
			"w".repeat(4001),
			true,
			true,
		],
		["words to the most a node hands on", "w".repeat(16_384), true, true],
		["words past it, which its reader drops", "w".repeat(16_385), false, false],
		["words to the most once trimmed", ` ${"w".repeat(16_384)} `, true, true],
		[
			"a link to the longest read",
			`https://tern.example/${"a".repeat(1979)}`,
			true,
			true,
		],
		[
			"a link past it",
			`https://tern.example/${"a".repeat(1980)}`,
			false,
			false,
		],
		[
			"a link that grows past it as it is read",
			`https://tern.example/${"\u00e9".repeat(400)}`,
			false,
			false,
		],
	])(
		"reaches its session in a seed of %s, or names none",
		(_what, words, reaches, read) => {
			const key = /^https?:\/\/\S+$/u.test(words.trim()) ? "link" : "words";
			const seed = sproutSeedFrom(
				JSON.stringify({ v: 1, [key]: words, quest_as: ID }),
			);

			expect(seedReaches(words, "worker")).toBe(reaches);
			expect(seed?.under).toBe(read ? ID : undefined);
			expect(reaches && !read, "names an id its reader drops").toBe(false);
		},
	);

	// A person's machine follows main when it is switched, not within
	// the hour: on 17 December 2026 the laptop's node still left out
	// the seed of words past 4000, ten hours after main's held 16384,
	// and a start naming an id there said an address nothing stood as.
	it("is named at a node's own socket only for words a node from before a brief's bound hands on", () => {
		const reaches = (["own", "worker"] as const).map((at) =>
			[4000, 4001].map((units) => seedReaches("w".repeat(units), at)),
		);

		expect(reaches).toEqual([
			[true, false],
			[true, true],
		]);
	});

	it("is not asked again where the node refused the start for another reason", async () => {
		const { run, asked } = inTurn([
			{
				code: 1,
				stdout: '{"Err":"skiff makes no quest under \\"QEST\\""}\n',
				stderr: "",
			},
			started,
		]);

		const answer = await sprout(MINTED, "/", run);

		expect(answer.ok, "the node's refusal stands").toBe(false);
		expect(asked).toHaveLength(1);
	});
});
