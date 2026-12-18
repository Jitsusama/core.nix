/**
 * A tree a carry was given and left, lying in its quest's scratch,
 * through real git: the carry takes nothing of it as a tree, so its
 * done file names it among what stayed of the scratch and counts it
 * as needed, whatever it holds and wherever in the scratch it lies,
 * and passes over unsaid only the tree it took.
 *
 * It is counted whether or not anything in it was changed: the carry
 * doesn't look, and a machine is turned down on that count.
 */

import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	detach,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { wrote } from "./support/scratch-archive.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261216-LEFT01";
const SESSION = "01a25000-left-in-scratch";

/** What a done file says of a tree its carry left in the scratch. */
const LEFT = "a tree its carry left";

/** What a done file says of a scratch that held nothing. */
const HELD_NOTHING = { files: 0, bytes: 0, stayed: [], stayedNeeded: 0 };

/** What stands in a scratch beside the trees a case leaves there. */
interface Beside {
	/** The tree on a branch that the carry takes, where there is one. */
	readonly taken?: string;
	readonly origin: string;
	readonly scratch: string;
}

/**
 * A session's carry from a home whose quest's scratch holds notes,
 * a tree on a branch with a commit no remote has, and whatever
 * `others` puts beside it there: what the carry answers, and what
 * its done file says of the scratch. Asked `whole`, it goes all or
 * nothing, but without those others where they are refused. A scratch
 * asked to be `bare` holds neither the notes nor the tree taken.
 */
async function carriedWith(
	others: (beside: Beside) => Promise<readonly string[]> = async () => [],
	{ whole = false, bare = false } = {},
) {
	const home = folder(made, "home");
	const scratch = join(home, "scratch", QUEST);
	const origin = await bareOrigin(made);
	mkdirSync(scratch, { recursive: true });
	if (!bare) wrote(scratch, "notes.md", "what was read\n");
	const taken = bare
		? undefined
		: await cloneAhead(origin, join(scratch, "taken"), "taken");
	const beside = await others({ taken, origin, scratch });
	const away = await carryAway({
		exec,
		into: join(scratch, "handover", "kestrel"),
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: home },
		trees: [...(taken === undefined ? [] : [taken]), ...beside],
		...(whole ? { whole, optional: beside } : {}),
		scratch,
	});
	const said = JSON.parse(readFileSync(away.file, "utf8")).scratch;
	return { kinds: away.trees.map((one) => one.kind), said };
}

/** A clone of the origin at `name` in the scratch, taken off its branch. */
const detachedAt =
	(name: string) =>
	async ({ origin, scratch }: Beside) => {
		const left = await cloneAt(origin, join(scratch, ...name.split("/")));
		await detach(left);
		return [left];
	};

describe("a tree a carry leaves that lies in its quest's scratch", () => {
	it("is named as staying and needed where it is on no branch, and the tree taken is passed over", async () => {
		const { kinds, said } = await carriedWith(detachedAt("left"));

		expect(kinds).toEqual(["carried", "skipped"]);
		// What git keeps of a tree differs by its release, so no weight is named.
		expect(said.stayed).toMatchObject([
			{ path: "left/", why: LEFT, needed: true },
		]);
		expect(said.stayed[0]?.bytes, "it says its weight").toBeGreaterThan(0);
		expect(said.stayed[0]?.entries, "and its entries").toBeGreaterThan(1);
		expect(said.stayedNeeded).toBe(1);
		expect(said.files, "the notes went").toBe(1);
	});

	it("is named so where it is a snapshot cut from the tree taken, whose .git is a file", async () => {
		const { kinds, said } = await carriedWith(async ({ taken, scratch }) => {
			const snapshot = join(scratch, "snapshot");
			await git(taken ?? "", "worktree", "add", "-q", "--detach", snapshot);
			return [snapshot];
		});

		expect(kinds).toEqual(["carried", "skipped"]);
		expect(said.stayed).toMatchObject([
			{ path: "snapshot/", why: LEFT, needed: true },
		]);
	});

	it("is named so too where the carry goes without it for having no origin", async () => {
		const { kinds, said } = await carriedWith(
			async ({ origin, scratch }) => {
				const alone = await cloneAt(origin, join(scratch, "own"));
				await git(alone, "remote", "remove", "origin");
				return [alone];
			},
			{ whole: true },
		);

		expect(kinds).toEqual(["carried", "refused"]);
		expect(said.stayed).toMatchObject([
			{ path: "own/", why: LEFT, needed: true },
		]);
	});

	// The walk stops at a folder that stays by its name, and counts it
	// as made again, so it never meets a tree that lies under one.
	it.each([
		["under the quest's temporary folder", "tmp/left"],
		["under a name build output goes by", "result-left"],
		["in a folder under such a name", "target/left"],
	])("is counted as needed %s", async (_where, name) => {
		const { kinds, said } = await carriedWith(detachedAt(name));

		expect(kinds).toEqual(["carried", "skipped"]);
		expect(said.stayed).toContainEqual(
			expect.objectContaining({ path: `${name}/`, why: LEFT, needed: true }),
		);
		expect(said.stayedNeeded).toBe(1);
	});

	it("is named, and nothing of it packed, where git reads no tree in it", async () => {
		const { kinds, said } = await carriedWith(
			async ({ scratch }) => {
				wrote(scratch, "plain/work.txt", "never a tree\n");
				return [join(scratch, "plain")];
			},
			{ whole: true },
		);

		expect(kinds).toEqual(["carried", "refused"]);
		expect(said.stayed).toEqual([
			{ path: "plain/", why: LEFT, needed: true, bytes: 13, entries: 1 },
		]);
		expect(said.files, "only the notes went").toBe(1);
	});

	it("is said nowhere where it is gone from the machine", async () => {
		const { kinds, said } = await carriedWith(async ({ scratch }) => [
			join(scratch, "gone"),
		]);

		expect(kinds).toEqual(["carried", "skipped"]);
		expect(said.stayed).toEqual([]);
		expect(said.files, "the notes went").toBe(1);
	});

	// Before, a tree named under the scratch had the done file say
	// nothing of a scratch, which whoever turns the machine down reads
	// as a scratch it was never told of, and keeps whole.
	it("leaves a scratch that holds nothing else said to have held nothing, where it is gone", async () => {
		const { kinds, said } = await carriedWith(
			async ({ scratch }) => [join(scratch, "gone")],
			{ bare: true },
		);

		expect(kinds).toEqual(["skipped"]);
		expect(said).toEqual(HELD_NOTHING);
	});

	it("has a scratch that holds nothing else say it stayed, where it stands", async () => {
		const { kinds, said } = await carriedWith(detachedAt("left"), {
			bare: true,
		});

		expect(kinds).toEqual(["skipped"]);
		expect(said.stayed).toMatchObject([
			{ path: "left/", why: LEFT, needed: true },
		]);
		expect(said.stayedNeeded).toBe(1);
	});

	it("has nothing stay of a scratch whose every tree went", async () => {
		const { kinds, said } = await carriedWith();

		expect(kinds).toEqual(["carried"]);
		expect(said.stayed).toEqual([]);
	});
});

describe("packing a scratch its carry left trees in", () => {
	it("names none that lies outside the scratch, or is not there", async () => {
		const scratch = folder(made, "scratch");
		const outside = folder(made, "outside");
		wrote(scratch, "notes.md", "what was read\n");

		const said = await packScratch({
			scratch,
			into: folder(made, "into"),
			name: `${SESSION}.scratch.tar`,
			taken: [],
			left: [outside, join(scratch, "gone"), `${scratch}-beside`],
		});

		expect(said?.stayed).toEqual([]);
		expect(said?.files).toBe(1);
	});
});
