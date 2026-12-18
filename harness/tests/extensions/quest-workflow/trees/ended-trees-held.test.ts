/**
 * The file that holds a machine's sweep of ended hyphae's trees to
 * listing: while it stands a pass lists, writes no list and releases
 * nothing, says so first, and says of each tree which pass takes it
 * once the file is removed.
 */

import {
	mkdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { LISTED_FIRST_MS } from "../../../../lib/core/work/listed-first.ts";
import { oneLine } from "../../../../lib/core/work/stranded.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	countedLine,
	heldLine,
	holdFile,
	MADE,
	MIB,
	pass,
	questWithTreesSealed,
	sealedWithATreeLeft,
	standing,
} from "../support/ended-trees.ts";
import { fixture } from "../support/sealed-trees.ts";

describe("a machine held to listing the trees of hyphae nobody will come back to", () => {
	it("only lists, writing no list and taking nothing, while the file that holds the machine to listing stands, and says what lifts it", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		const kept = join(fixture.root, "hypha-trees-listed.json");
		const before = readFileSync(kept, "utf8");
		writeFileSync(holdFile(), "the disk's owner reads the first list\n");

		const { told, logged } = await pass(MADE + LISTED_FIRST_MS);

		expect(told).toEqual([
			heldLine(holdFile(), "the disk's owner reads the first list"),
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: left standing while the hold stands, first listed a day or more before; the first pass once it is lifted releases it, its provider told that its work has ended, where it reads the same then.`,
			countedLine(1, 0),
		]);
		expect(logged).toEqual([]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
		expect(readFileSync(kept, "utf8")).toBe(before);
	});

	it("is held the same way by the file that holds the machine's whole sweep, the old file standing or not", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();
		const whole = join(fixture.root, "sweep-list-only");
		writeFileSync(whole, "sixteen days off\n");

		const { told, logged } = await pass(MADE, { sweepHeldAt: whole });

		expect(told).toEqual([
			heldLine(whole, "sixteen days off"),
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: left standing while the hold stands; once it is lifted a pass a day after its first listing releases it, its provider told that its work has ended, where it reads the same then.`,
			countedLine(1, 0),
		]);
		expect(logged).toEqual([]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
		expect(standing(join(fixture.root, "hypha-trees-listed.json"))).toBe(
			"gone",
		);
	});

	it("writes no list at a first pass while the machine is held to listing, and says the tree's day begins once the hold is lifted", async () => {
		const { state, path } = await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");

		const { told } = await pass(MADE);

		expect(told).toEqual([
			heldLine(holdFile()),
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: left standing while the hold stands; once it is lifted a pass a day after its first listing releases it, its provider told that its work has ended, where it reads the same then.`,
			countedLine(1, 0),
		]);
		expect(standing(join(fixture.root, "hypha-trees-listed.json"))).toBe(
			"gone",
		);
	});

	it("releases at the first pass once the hold is lifted a tree first listed a day before, as each held pass said it would", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		writeFileSync(holdFile(), "");
		await pass(MADE + 3 * LISTED_FIRST_MS);
		const held = [...asked];
		rmSync(holdFile());

		await pass(MADE + 3 * LISTED_FIRST_MS + 1);

		expect(held).toEqual([]);
		expect(asked.map((input) => input.path)).toEqual([path]);
	});

	it("says the hold at a pass asked only to list too, so a file just laid is known read", async () => {
		const { state, path } = await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");

		const { told } = await pass(MADE, { listOnly: true });

		expect(told).toEqual([
			heldLine(holdFile()),
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: would be released, its provider told that its work has ended.`,
			countedLine(1, 0),
		]);
	});

	it.each([
		{
			when: "releases a tree",
			laying: {
				log: (line: Record<string, unknown>) => {
					if ("hyphaTreeAsked" in line) writeFileSync(holdFile(), "");
				},
			},
		},
		{
			when: "waits between two takes",
			laying: { between: async () => writeFileSync(holdFile(), "") },
		},
	])(
		"stops the takes still to come where the hold is laid while a pass $when",
		async ({ laying }) => {
			const { asked } = await questWithTreesSealed(["one", "two"]);
			await pass(MADE);

			const { told } = await pass(MADE + LISTED_FIRST_MS, laying);

			expect(asked).toHaveLength(1);
			expect(told.at(-1)).toBe(
				`hypha trees: this machine stood down for the hold laid at ${holdFile()} since this pass began with 1 tree still to release; a pass after it releases the rest.`,
			);
		},
	);

	it("reads the hold from the work state folder, beside the sweep's log, where it is told no other place", async () => {
		const { asked } = await sealedWithATreeLeft();
		await pass(MADE);
		vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
		mkdirSync(stateDir("work"), { recursive: true });
		const laid = join(stateDir("work"), "hypha-trees-list-only");
		writeFileSync(laid, "");

		const { told } = await pass(MADE + LISTED_FIRST_MS, { heldAt: undefined });

		expect(told[0]).toBe(heldLine(laid));
		expect(asked).toEqual([]);
	});

	it.each([
		{
			there: "a folder",
			lay: () => mkdirSync(holdFile()),
			says: "",
		},
		{
			there: "a link to nothing",
			lay: () => symlinkSync(join(fixture.root, "nowhere"), holdFile()),
			says: "",
		},
		{
			there: "a file past what a pass reads of one",
			lay: () => writeFileSync(holdFile(), "held ".repeat(1000)),
			says: "",
		},
		{
			there: "a file whose first line runs long, over several lines",
			lay: () =>
				writeFileSync(holdFile(), `${"x".repeat(300)}.\na second line\n`),
			says: "x".repeat(200),
		},
		{
			there: "a file whose first line holds a control character",
			lay: () => writeFileSync(holdFile(), "read\u001b[2Jfirst\n"),
			says: oneLine("read\u001b[2Jfirst"),
		},
	])(
		"is held by $there at the hold's name, and says of it only what one line holds",
		async ({ lay, says }) => {
			const { asked, path } = await sealedWithATreeLeft();
			await pass(MADE);
			lay();

			const { told } = await pass(MADE + LISTED_FIRST_MS);

			expect(told[0]).toBe(heldLine(holdFile(), says));
			expect(told[0]).not.toContain("\u001b");
			expect(asked).toEqual([]);
			expect(standing(path)).toBe("stands");
		},
	);

	it("releases again once that file is removed, a day after the pass that then lists the tree", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");
		await pass(MADE);
		await pass(MADE + LISTED_FIRST_MS);
		rmSync(holdFile());

		await pass(MADE + 2 * LISTED_FIRST_MS);
		const listed = [...asked];
		await pass(MADE + 3 * LISTED_FIRST_MS);

		expect(listed).toEqual([]);
		expect(asked.map((input) => input.path)).toEqual([path]);
	});

	it("only lists where it can't tell whether that file stands", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		const flat = join(fixture.root, "no-folder");
		writeFileSync(flat, "");
		const heldAt = join(flat, "hypha-trees-list-only");

		const { told } = await pass(MADE + LISTED_FIRST_MS, { heldAt });

		const opens = `hypha trees: this machine's passes only list, writing no list and releasing nothing, since whether ${heldAt} stands couldn't be read (`;
		expect(told[0]?.slice(0, opens.length)).toBe(opens);
		expect(told[0]?.slice(opens.length)).toMatch(
			/^.+\); a pass once it can be read, and no such file stands, releases each tree first listed a day or more before, and lists the rest for a day first\.$/,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("says a held machine's list as an hourly pass counts it, not walked whole", async () => {
		await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");
		const most: number[] = [];

		await pass(MADE, {
			sight: {
				measured: async (_path, walked) => {
					most.push(walked);
					return { files: 3, bytes: 5 * MIB, more: false };
				},
			},
		});

		expect(most).toEqual([SWEEP_NUMBERS.countedEntries]);
	});
});
