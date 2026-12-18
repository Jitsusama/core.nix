/**
 * The one carry that stages in its hypha's own scratch: a parked
 * session packed by a run in its fence (stage.ts's `stagingWithin`),
 * which can't write the folder beside the scratches. It stages
 * there only for the length of its work, sweeps there what an
 * earlier pack left, and takes the folder away when nothing is left
 * in it. Where that folder is read-only is the fence's to show
 * (pack-parked-fenced.process.test.ts); here, that one that can be
 * written is found so.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	STAGED_APART_RUNS_MS,
	staged,
	stagesBeside,
	stagingInScratch,
	stagingOf,
	stagingWithin,
} from "../../../../lib/internal/carry/stage.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261218-WITHIN";

/** A handover of {@link QUEST}'s, not yet made, under scratches of its own. */
const handover = (): string =>
	join(folder(made, "scratches"), QUEST, "handover", "kestrel");

/** Stages one file for `owner` and places it in `into` as `name`. */
const places = (into: string, owner: string, name: string) =>
	staged(into, owner, async (stage) => {
		mkdirSync(into, { recursive: true });
		writeFileSync(join(stage.folder, name), "carried\n");
		stage.place([name], []);
		return stage.folder;
	});

describe("a carry staged in its hypha's own scratch", () => {
	it("names the hypha's temporary folder, which no archive packs and no share reads", () => {
		const into = handover();

		expect(stagingInScratch(into), "under the scratch's tmp").toBe(
			join(dirname(dirname(into)), "tmp", ".carrying"),
		);
	});

	it("stages there and not beside the scratches, and places what it staged", async () => {
		const into = handover();
		const root = stagingInScratch(into);

		const stagedIn = await stagingWithin(root, () =>
			places(into, "s-1", "s-1.jsonl"),
		);

		expect(dirname(stagedIn), "it staged in the scratch").toBe(root);
		expect(
			readFileSync(join(into, "s-1.jsonl"), "utf8"),
			"what it staged was placed",
		).toBe("carried\n");
		expect(
			existsSync(stagingOf(into)),
			"and nothing was made beside the scratches",
		).toBe(false);
	});

	it("takes its folder away when it ends with nothing left in it", async () => {
		const into = handover();
		const root = stagingInScratch(into);

		await stagingWithin(root, () => places(into, "s-1", "s-1.jsonl"));

		expect(existsSync(root), "the staging folder is gone").toBe(false);
		expect(
			existsSync(dirname(root)),
			"and the temporary folder it lay in stays",
		).toBe(true);
	});

	it("takes its folder away when its work fails, too", async () => {
		const into = handover();
		const root = stagingInScratch(into);

		const failed = stagingWithin(root, () =>
			staged(into, "s-1", async () => {
				throw new Error("the carry failed");
			}),
		);

		await expect(failed, "the failure is the work's own").rejects.toThrow(
			"the carry failed",
		);
		expect(existsSync(root), "the staging folder is gone").toBe(false);
	});

	it("leaves there what another pack, whose process it can't ask after, staged lately", async () => {
		const into = handover();
		const root = stagingInScratch(into);
		const theirs = join(root, "carrying-theirs");
		mkdirSync(join(theirs, ".before"), { recursive: true });
		const record = {
			into,
			owner: "s-2",
			machine: hostname(),
			pid: 8,
			pidSpace: "pid:[1]",
			placed: [],
		};
		writeFileSync(join(theirs, ".carry.json"), JSON.stringify(record));

		await stagingWithin(root, () => places(into, "s-1", "s-1.jsonl"));

		expect(readdirSync(root), "the other pack's folder stands").toEqual([
			"carrying-theirs",
		]);
	});

	it("finishes there what a pack that went long ago left, as the next carry beside the scratches would", async () => {
		const into = handover();
		const root = stagingInScratch(into);
		const theirs = join(root, "carrying-theirs");
		mkdirSync(join(theirs, ".before"), { recursive: true });
		mkdirSync(into, { recursive: true });
		writeFileSync(join(into, "s-2.jsonl"), "placed, and no done file\n");
		const record = {
			into,
			owner: "s-2",
			machine: hostname(),
			pid: 8,
			pidSpace: "pid:[1]",
			placed: ["s-2.jsonl"],
		};
		writeFileSync(join(theirs, ".carry.json"), JSON.stringify(record));
		const long = (Date.now() - STAGED_APART_RUNS_MS - 60_000) / 1000;
		utimesSync(join(theirs, ".carry.json"), long, long);

		await stagingWithin(root, () => places(into, "s-1", "s-1.jsonl"));

		expect(
			existsSync(join(into, "s-2.jsonl")),
			"what it placed with no done file comes out",
		).toBe(false);
		expect(existsSync(root), "and its folder is gone with the rest").toBe(
			false,
		);
	});
});

describe("whether a carry can stage beside the scratches", () => {
	it("is yes where that folder can be made and written, and makes it", () => {
		const into = handover();

		expect(stagesBeside(into), "a folder this account writes").toBe(true);
		expect(existsSync(stagingOf(into)), "made as a carry makes it").toBe(true);
	});

	it("throws, never answering no, where a link stands in its place", () => {
		const into = handover();
		const beside = dirname(stagingOf(into));
		mkdirSync(dirname(beside), { recursive: true });
		writeFileSync(beside, "no folder\n");

		expect(
			() => stagesBeside(into),
			"only a read-only folder sends a carry to the scratch",
		).toThrow(/is a link or no folder/u);
	});
});
