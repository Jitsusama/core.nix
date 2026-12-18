/**
 * What `pi-carry shed` does with an ended hypha's scratch that holds
 * a folder closed to the account that asks: its own, as a killed
 * test's fixtures are, is opened as the look meets it and the scratch
 * goes; another account's keeps the scratch whole. Nothing but a
 * folder that refused is ever opened, none is opened unwritten, and
 * none while anything keeps the scratch.
 */

import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { OPEN_FILES } from "../../../../lib/internal/carry/held-folder.ts";
import { openedOwn } from "../../../../lib/internal/carry/opened-own.ts";
import type { EndedShed } from "../../../../lib/internal/carry/shed-ended.ts";
import {
	endedScratch,
	machine,
	machineThatListed,
	recordedIn,
	recordSays,
	removeMade,
	shed,
	tempApart,
} from "./support/ended.ts";

/**
 * Root reads what a folder's mode refuses, so nothing is closed to
 * it; and a folder is opened only where the system names open files.
 */
const UNMET = process.getuid?.() === 0 || OPEN_FILES === null;

const FIRST =
	"No ask on this machine had named an ended hypha's scratch that would go, so this one lists it and takes nothing: ask again and it goes.";

afterEach(removeMade);

/**
 * What a killed test left in a scratch, under two of its names: a
 * folder closed whole, holding a read-only one, and a file closed
 * whole under `tmp`, and under `lab` a folder that may be listed and
 * not searched, which holds a closed one, beside one that is only
 * read-only. They hold 10 bytes, the scratch 21 with them.
 */
function closedFixtures(scratch: string) {
	const sealed = join(scratch, "tmp", "sealed");
	const inner = join(sealed, "inner");
	const key = join(scratch, "tmp", "key");
	const listed = join(scratch, "lab", "listed-only");
	const within = join(listed, "in");
	const kept = join(scratch, "lab", "read-only");
	disk.mkdirSync(inner, { recursive: true });
	disk.mkdirSync(within, { recursive: true });
	disk.mkdirSync(kept);
	disk.writeFileSync(join(sealed, "core"), "dump");
	disk.writeFileSync(join(within, "out"), "ran");
	disk.writeFileSync(key, "key");
	disk.chmodSync(key, 0o000);
	disk.chmodSync(inner, 0o500);
	disk.chmodSync(sealed, 0o000);
	disk.chmodSync(within, 0o000);
	disk.chmodSync(listed, 0o400);
	disk.chmodSync(kept, 0o500);
	return { sealed, inner, key, listed, within, kept };
}

/** The mode bits of what lies at `path`. */
const modeOf = (path: string): number => disk.lstatSync(path).mode & 0o777;

/** The folders the machine's record says an ask was about to open. */
const openingsIn = (state: string): unknown[] =>
	recordedIn(state)
		.filter((row) => "did" in row && row.did === "opening")
		.map((row) => ("folder" in row ? row.folder : undefined))
		.sort();

const OPENED = ["lab/listed-only", "lab/listed-only/in", "tmp/sealed"];

describe.skipIf(UNMET)(
	"an ended hypha's scratch holding closed folders",
	() => {
		it("goes whole where they are the asking account's own, counting what they hold", async () => {
			const at = machineThatListed();
			endedScratch(at);
			closedFixtures(at.scratch);

			const { lines, why } = await shed(at);

			expect(why).toBeUndefined();
			expect(lines).toEqual([
				{
					kind: "scratch",
					path: at.scratch,
					did: "let go",
					bytes: 21,
					aside: [],
				},
			]);
			expect(disk.existsSync(at.scratch), "it is gone whole").toBe(false);
			expect(openingsIn(at.state)).toEqual(OPENED);
		});

		it("is listed with all its bytes by a machine's first ask, which opens the folders that refused, each written down, and nothing else", async () => {
			const at = machine();
			endedScratch(at);
			const { sealed, inner, key, listed, within, kept } = closedFixtures(
				at.scratch,
			);

			const { lines, why } = await shed(at);

			expect(why).toBe(FIRST);
			expect(lines).toEqual([
				{ kind: "scratch", path: at.scratch, did: "listed", bytes: 21 },
			]);
			expect(
				[sealed, listed, within, inner, kept, key].map(modeOf),
				"three that refused, then a read-only one under one of them, one beside, and a closed file",
			).toEqual([0o700, 0o700, 0o700, 0o500, 0o500, 0o000]);
			expect(openingsIn(at.state)).toEqual(OPENED);
		});

		type Over = (at: ReturnType<typeof machine>) => Partial<EndedShed>;
		const processWorks: Over = () => ({ working: () => [4242] });
		const sessionSits: Over = () => {
			let asked = 0;
			return {
				seated: () => (asked++ === 0 ? undefined : "A session sits."),
			};
		};
		const tempInUse: Over = (at) => {
			const { temps, temp } = tempApart(at);
			return { temps, working: (folder) => (folder === temp ? [77] : []) };
		};

		it.each([
			[
				"a process works in it",
				processWorks,
				"Process 4242 works in it or has a file open in it.",
			],
			[
				"a session has come to sit in its hypha",
				sessionSits,
				"A session sits.",
			],
			[
				"its hypha's temporary folder is in use",
				tempInUse,
				"Its hypha's temporary folder is in use, so it stays with it.",
			],
		])(
			"opens nothing, and stays, where %s by the time a closed folder is met",
			async (_what, over, said) => {
				const at = machineThatListed();
				endedScratch(at);
				const { sealed, listed } = closedFixtures(at.scratch);

				const { lines } = await shed(at, over(at));

				const scratch = lines.find((line) => line.kind === "scratch");
				expect(scratch).toMatchObject({ did: "stays", why: said });
				expect([sealed, listed].map(modeOf), "the closed folders").toEqual([
					0o000, 0o400,
				]);
			},
		);

		it("opens nothing where the hypha's record doesn't say it ended", async () => {
			const at = machineThatListed();
			endedScratch(at);
			const { sealed, listed } = closedFixtures(at.scratch);
			recordSays(at, "active");

			const { why } = await shed(at);

			expect(why).toBe("Its hypha's record here doesn't say it has ended.");
			expect([sealed, listed].map(modeOf), "the closed folders").toEqual([
				0o000, 0o400,
			]);
		});

		it("stays whole, its modes as they were, where the folder that refuses is another account's", async () => {
			const at = machineThatListed();
			endedScratch(at);
			const { sealed, listed } = closedFixtures(at.scratch);
			const another = (process.getuid?.() ?? 0) + 1;

			const { why } = await shed(at, { account: another });

			expect(why).toBe(
				"tmp/sealed in it can't be read by this account, so it stays whole.",
			);
			expect([sealed, listed].map(modeOf), "the closed folders").toEqual([
				0o000, 0o400,
			]);
			expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(
				true,
			);
		});

		it("stays whole, and says it is its own, where its own folder can't be opened, asked of it once", async () => {
			const at = machineThatListed();
			endedScratch(at);
			const { sealed } = closedFixtures(at.scratch);
			const asked: string[] = [];
			const open = (folder: string) => {
				asked.push(folder);
				return false;
			};

			const { why } = await shed(at, { open });

			expect(why).toBe(
				"tmp/sealed in it is closed to this account, its owner, and couldn't be opened, so it stays whole.",
			);
			expect(asked).toEqual([sealed]);
			expect(modeOf(sealed), "the closed folder").toBe(0o000);
		});

		it("stays whole where one of two won't open, the one opened before it left open", async () => {
			const at = machineThatListed();
			endedScratch(at);
			const { sealed, listed } = closedFixtures(at.scratch);
			const open: EndedShed["open"] = (folder, account) =>
				folder === sealed && openedOwn(folder, account);

			const { why } = await shed(at, { open });

			expect(why).toBe(
				"lab/listed-only in it is closed to this account, its owner, and couldn't be opened, so it stays whole.",
			);
			expect([sealed, listed].map(modeOf), "the two folders").toEqual([
				0o700, 0o400,
			]);
			expect(disk.existsSync(join(sealed, "core")), "nothing went").toBe(true);
		});

		it("opens no folder it can't write down in the machine's record first", async () => {
			const at = machineThatListed();
			endedScratch(at);
			const { sealed } = closedFixtures(at.scratch);
			disk.mkdirSync(join(at.state, "shed.jsonl"));

			const { why } = await shed(at);

			expect(why).toBe(
				"tmp/sealed in it is closed to this account, its owner, and couldn't be opened, so it stays whole.",
			);
			expect(modeOf(sealed), "the closed folder").toBe(0o000);
		});

		it("never opens the scratch's own folder, which stays where its names can't be reached", async () => {
			const at = machineThatListed();
			endedScratch(at);
			disk.chmodSync(at.scratch, 0o400);

			const { why } = await shed(at);

			expect(why).toBe(
				"tmp in it can't be read by this account, so it stays whole.",
			);
			expect(modeOf(at.scratch), "the scratch's own folder").toBe(0o400);
		});

		it("opens no copy the machine moved aside, which stays closed while the rest goes", async () => {
			const at = machineThatListed();
			endedScratch(at);
			closedFixtures(at.scratch);
			const aside = join(at.scratch, ".tmp.before-share-1");
			disk.mkdirSync(aside);
			disk.chmodSync(aside, 0o000);

			const { lines } = await shed(at);

			expect(lines).toEqual([
				{
					kind: "scratch",
					path: at.scratch,
					did: "let go",
					bytes: 21,
					aside: [".tmp.before-share-1"],
				},
			]);
			expect(modeOf(aside), "the copy aside").toBe(0o000);
			expect(disk.readdirSync(at.scratch)).toEqual([".tmp.before-share-1"]);
		});
	},
);
