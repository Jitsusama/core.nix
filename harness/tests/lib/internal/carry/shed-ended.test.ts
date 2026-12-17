/**
 * What `pi-carry shed` takes of an ended hypha's scratch, asked by a
 * node that couldn't empty it, and what keeps it: a record that
 * doesn't say the hypha ended, a session or a process still in it, a
 * folder this account can't read, and a machine's first ask, which
 * only lists.
 */

import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type EndedLine,
	type EndedShed,
	shedEnded,
} from "../../../../lib/internal/carry/shed-ended.ts";
import { removeNamedIn } from "../../../../lib/internal/files/remove-tree.ts";
import { folder, removeAll } from "./support/machines.ts";

const HYPHA = "QEST-20261203-AAAAAA";
const ROOT = process.getuid?.() === 0;
const FIRST =
	"No ask on this machine had named an ended hypha's scratch that would go, so this one lists it and takes nothing: ask again and it goes.";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine: its scratches, its hyphae's records and its own record of what it took. */
function machine() {
	const home = folder(made, "home");
	const root = join(home, "scratch");
	const records = join(home, "hyphae");
	const state = join(home, "state", "ended-scratch");
	disk.mkdirSync(root, { recursive: true });
	return { home, root, records, state, scratch: join(root, HYPHA) };
}

/** Writes the hypha's record on the machine, saying `status`. */
function recordSays(at: { records: string }, status: string): void {
	disk.mkdirSync(join(at.records, HYPHA), { recursive: true });
	disk.writeFileSync(
		join(at.records, HYPHA, "README.md"),
		`---\nid: ${HYPHA}\nstatus: ${status}\n---\n\n# A Hypha\n`,
	);
}

/** An ended hypha's scratch holding 11 bytes in two files, one in a folder. */
function endedScratch(at: { records: string; scratch: string }): void {
	recordSays(at, "concluded");
	disk.mkdirSync(join(at.scratch, "tmp", "lab"), { recursive: true });
	disk.writeFileSync(join(at.scratch, "tmp", "lab", "out.o"), "built\n");
	disk.writeFileSync(join(at.scratch, "notes"), "kept\n");
}

/** A machine one of whose asks has already listed a scratch that would go. */
function machineThatListed() {
	const at = machine();
	disk.mkdirSync(at.state, { recursive: true });
	disk.writeFileSync(join(at.state, ".listed"), "");
	return at;
}

/** Asks the scratch shed; answers what was said and why it stays, if it does. */
async function shed(
	at: { root: string; records: string; state: string },
	over: Partial<EndedShed> = {},
): Promise<{ lines: EndedLine[]; why: string | undefined }> {
	const lines: EndedLine[] = [];
	const why = await shedEnded({
		hypha: HYPHA,
		root: at.root,
		records: at.records,
		state: at.state,
		seated: () => undefined,
		working: () => [],
		say: (line) => lines.push(line),
		...over,
	});
	return { lines, why };
}

/** What the machine's record holds, each line without its time. */
function recordedIn(state: string): object[] {
	return disk
		.readFileSync(join(state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => {
			const { at: _at, ...rest } = JSON.parse(line);
			return rest;
		});
}

describe("an ended hypha's scratch asked shed", () => {
	it("is said gone where none lies there, and nothing is written down", async () => {
		const at = machine();
		recordSays(at, "concluded");

		const { lines, why } = await shed(at);

		expect(lines).toEqual([{ kind: "scratch", path: at.scratch, did: "gone" }]);
		expect(why).toBeUndefined();
		expect(disk.existsSync(at.state), "no record is begun").toBe(false);
	});

	it("is listed with its bytes by a machine's first ask, which takes nothing", async () => {
		const at = machine();
		endedScratch(at);

		const { lines, why } = await shed(at);

		expect(lines).toEqual([
			{ kind: "scratch", path: at.scratch, did: "listed", bytes: 11 },
		]);
		expect(why).toBe(FIRST);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
		expect(recordedIn(at.state)).toEqual([
			{ hypha: HYPHA, path: at.scratch, did: "listed", bytes: 11 },
		]);
	});

	it("goes whole at the ask after the one that listed it, written down before and after", async () => {
		const at = machine();
		endedScratch(at);
		await shed(at);

		const { lines, why } = await shed(at);

		expect(lines).toEqual([
			{
				kind: "scratch",
				path: at.scratch,
				did: "let go",
				bytes: 11,
				aside: [],
			},
		]);
		expect(why).toBeUndefined();
		expect(disk.existsSync(at.scratch), "it is gone").toBe(false);
		expect(recordedIn(at.state).slice(1)).toEqual([
			{ hypha: HYPHA, path: at.scratch, did: "going", bytes: 11 },
			{ hypha: HYPHA, path: at.scratch, did: "let go", bytes: 11, aside: [] },
		]);
	});

	it("leaves no mark where a first ask found nothing that would go", async () => {
		const at = machine();
		endedScratch(at);
		recordSays(at, "active");

		await shed(at);
		recordSays(at, "retired");
		const { lines } = await shed(at);

		expect(
			lines.map((line) => line.did),
			"still a first ask",
		).toEqual(["listed"]);
	});

	it("stays where its hypha's record doesn't say it has ended", async () => {
		const at = machineThatListed();
		endedScratch(at);
		recordSays(at, "active");

		const { lines, why } = await shed(at);

		const said = "Its hypha's record here doesn't say it has ended.";
		expect(lines).toEqual([
			{ kind: "scratch", path: at.scratch, did: "stays", why: said },
		]);
		expect(why).toBe(said);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where its hypha's record says ended only below its opening lines", async () => {
		const at = machineThatListed();
		endedScratch(at);
		disk.writeFileSync(
			join(at.records, HYPHA, "README.md"),
			"---\nstatus: active\n---\n\nstatus: concluded\n",
		);

		const { why } = await shed(at);

		expect(why).toBe("Its hypha's record here doesn't say it has ended.");
	});

	it("stays where its hypha has no record here to read", async () => {
		const at = machineThatListed();
		endedScratch(at);
		disk.rmSync(join(at.records, HYPHA), { recursive: true });

		const { lines, why } = await shed(at);

		expect(why).toBe(
			"Its hypha's record here can't be read, so whether it has ended can't be told.",
		);
		expect(lines.map((line) => line.did)).toEqual(["stays"]);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where a session of its hypha may run here", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const seated = "Session s-2 of its hypha runs on this machine, or may.";

		const { why } = await shed(at, { seated: () => seated });

		expect(why).toBe(seated);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where a process works in it, asked of the folder as the disk names it", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const asked: string[] = [];

		const { why } = await shed(at, {
			working: (dir) => {
				asked.push(dir);
				return [4321];
			},
		});

		expect(why).toBe("Process 4321 works in it or has a file open in it.");
		expect(asked).toEqual([disk.realpathSync(at.scratch)]);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where a conversation a host keeps is open in it", async () => {
		const at = machineThatListed();
		endedScratch(at);

		const { why } = await shed(at, { working: () => ["c-7"] });

		expect(why).toBe("Conversation c-7, kept by a host here, is open in it.");
	});

	it.skipIf(ROOT)(
		"stays whole where a folder in it can't be read by this account",
		async () => {
			const at = machineThatListed();
			endedScratch(at);
			const sealed = join(at.scratch, "tmp", "lab");
			disk.chmodSync(sealed, 0o000);

			const { why } = await shed(at).finally(() =>
				disk.chmodSync(sealed, 0o755),
			);

			expect(why).toBe(
				"tmp/lab in it can't be read by this account, so it stays whole.",
			);
			expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(
				true,
			);
		},
	);

	it("stays whole where it can't be looked through in the time a look has", async () => {
		const at = machineThatListed();
		endedScratch(at);
		let clock = 0;

		const { why } = await shed(at, {
			now: () => {
				clock += 200_000;
				return clock;
			},
		});

		expect(why).toBe(
			"It couldn't be looked through in five minutes, so it stays whole.",
		);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where its going can't be written down first", async () => {
		const at = machine();
		endedScratch(at);
		disk.mkdirSync(at.state, { recursive: true });
		disk.writeFileSync(join(at.state, ".listed"), "");
		disk.mkdirSync(join(at.state, "shed.jsonl"));

		const { lines, why } = await shed(at);

		expect(why).toBe(
			"It couldn't be written down in this machine's record before it goes, so it stays.",
		);
		expect(lines.map((line) => line.did)).toEqual(["stays"]);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("keeps the machine's own copies moved aside, and names them", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const aside = ".notes.before-share-20261127T000000Z";
		disk.writeFileSync(join(at.scratch, aside), "this machine's own\n");
		disk.writeFileSync(join(at.scratch, "notes.before-share-1"), "undotted\n");
		disk.writeFileSync(join(at.scratch, ".hidden"), "dotted\n");

		const { lines, why } = await shed(at);

		expect(lines).toEqual([
			{
				kind: "scratch",
				path: at.scratch,
				did: "let go",
				bytes: 27,
				aside: [aside],
			},
		]);
		expect(why).toBeUndefined();
		expect(disk.readdirSync(at.scratch), "only the copy is left").toEqual([
			aside,
		]);
	});

	it("unlinks a scratch that is a link, and opens nothing it leads to", async () => {
		const at = machineThatListed();
		recordSays(at, "concluded");
		const elsewhere = join(at.home, "elsewhere");
		disk.mkdirSync(elsewhere);
		disk.writeFileSync(join(elsewhere, "theirs"), "not the hypha's\n");
		disk.symlinkSync(elsewhere, at.scratch);
		const asked: string[] = [];

		const { lines, why } = await shed(at, {
			working: (dir) => {
				asked.push(dir);
				return [];
			},
		});

		expect(lines).toEqual([
			{ kind: "scratch", path: at.scratch, did: "let go", bytes: 0, aside: [] },
		]);
		expect(why).toBeUndefined();
		expect(
			disk.lstatSync(at.scratch, { throwIfNoEntry: false }),
		).toBeUndefined();
		expect(disk.readdirSync(elsewhere), "what it led to stands").toEqual([
			"theirs",
		]);
		expect(asked, "nothing it leads to is asked after").toEqual([]);
	});

	it("takes a folder in it that nothing may write, as a kept module cache is", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const cache = join(at.scratch, "cache", "mod");
		disk.mkdirSync(cache, { recursive: true });
		disk.writeFileSync(join(cache, "go.sum"), "sums\n");
		disk.chmodSync(join(cache, "go.sum"), 0o444);
		disk.chmodSync(cache, 0o555);
		disk.chmodSync(join(at.scratch, "cache"), 0o555);

		const { lines, why } = await shed(at);

		expect(why).toBeUndefined();
		expect(lines.map((line) => line.did)).toEqual(["let go"]);
		expect(lines[0]?.bytes).toBe(16);
		expect(disk.existsSync(at.scratch), "it is gone whole").toBe(false);
	});

	it("says what is left where a removal begun didn't finish, and fails", async () => {
		const at = machineThatListed();
		endedScratch(at);

		const { lines, why } = await shed(at, {
			remove: (held, name) => {
				if (name === "tmp") throw new Error("tmp: Permission denied");
				removeNamedIn(held, name);
			},
		});

		const said = "What is left of it wouldn't go: tmp: Permission denied.";
		expect(lines).toEqual([
			{ kind: "scratch", path: at.scratch, did: "kept", why: said },
		]);
		expect(why).toBe(said);
		expect(disk.existsSync(join(at.scratch, "notes")), "the rest went").toBe(
			false,
		);
		expect(
			disk.existsSync(join(at.scratch, "tmp", "lab")),
			"what stuck stands",
		).toBe(true);
		expect(recordedIn(at.state).map((line) => (line as EndedLine).did)).toEqual(
			["going", "kept"],
		);
	});

	it("says what stands in it still where the removal left a name that is no copy aside", async () => {
		const at = machineThatListed();
		endedScratch(at);

		const { lines, why } = await shed(at, {
			remove: (held, name) => {
				if (name !== "notes") removeNamedIn(held, name);
			},
		});

		const said = "What is left of it wouldn't go: notes stands in it still.";
		expect(lines).toEqual([
			{ kind: "scratch", path: at.scratch, did: "kept", why: said },
		]);
		expect(why).toBe(said);
	});

	it("names both where two names stand in it still, and counts the rest from three", async () => {
		const at = machineThatListed();
		endedScratch(at);
		disk.writeFileSync(join(at.scratch, "drafts"), "more\n");
		const leaves =
			(kept: readonly string[]) => (held: string, name: string) => {
				if (!kept.includes(name)) removeNamedIn(held, name);
			};

		const three = await shed(at, {
			remove: leaves(["drafts", "notes", "tmp"]),
		});
		const two = await shed(at, { remove: leaves(["drafts", "notes"]) });

		expect(three.why).toBe(
			"What is left of it wouldn't go: drafts and 2 more stand in it still.",
		);
		expect(two.why).toBe(
			"What is left of it wouldn't go: drafts and notes stand in it still.",
		);
	});

	it("names it as it was asked for, and asks after it as the disk names it", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const linked = join(at.home, "linked");
		disk.symlinkSync(at.root, linked);
		const asked: string[] = [];

		const { lines, why } = await shed(
			{ ...at, root: linked },
			{
				working: (dir) => {
					asked.push(dir);
					return [];
				},
			},
		);

		const path = join(linked, HYPHA);
		expect(lines).toEqual([
			{ kind: "scratch", path, did: "let go", bytes: 11, aside: [] },
		]);
		expect(why).toBeUndefined();
		expect(asked).toEqual([join(disk.realpathSync(at.root), HYPHA)]);
		expect(
			recordedIn(at.state).map((line) => (line as EndedLine).path),
		).toEqual([path, path]);
		expect(disk.existsSync(at.scratch), "it is gone").toBe(false);
	});

	it("stays, and is not said gone, where this account's folder of scratches isn't there", async () => {
		const at = machineThatListed();
		recordSays(at, "concluded");
		const root = join(at.home, "no-such-root");

		const { lines, why } = await shed({ ...at, root });

		const said = `This account's folder of scratches, ${root}, isn't there, so whether its scratch stands can't be told.`;
		expect(lines).toEqual([
			{ kind: "scratch", path: join(root, HYPHA), did: "stays", why: said },
		]);
		expect(why).toBe(said);
	});

	it("removes from the folder it looked through, though its name is a link by then", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const elsewhere = join(at.home, "elsewhere");
		disk.mkdirSync(elsewhere);
		disk.writeFileSync(join(elsewhere, "notes"), "not the hypha's\n");
		const moved = join(at.home, "moved");

		await shed(at, {
			remove: (held, name) => {
				if (!disk.existsSync(moved)) {
					disk.renameSync(at.scratch, moved);
					disk.symlinkSync(elsewhere, at.scratch);
				}
				removeNamedIn(held, name);
			},
		});

		expect(
			disk.readdirSync(elsewhere),
			"what the link leads to stands",
		).toEqual(["notes"]);
		expect(
			disk.readdirSync(moved),
			"the folder looked through is emptied",
		).toEqual([]);
	});

	it("keeps it where its name is a link by the time it would go", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const elsewhere = join(at.home, "elsewhere");
		disk.mkdirSync(elsewhere);
		disk.writeFileSync(join(elsewhere, "notes"), "not the hypha's\n");

		const { lines } = await shed(at, {
			working: () => {
				disk.renameSync(at.scratch, join(at.home, "moved"));
				disk.symlinkSync(elsewhere, at.scratch);
				return [];
			},
		});

		expect(lines.map((line) => line.did)).toEqual(["kept"]);
		expect(lines[0]?.why).toMatch(
			/can't be held as a folder of its own by now/,
		);
		expect(
			disk.readdirSync(elsewhere),
			"what the link leads to stands",
		).toEqual(["notes"]);
		expect(
			disk.readdirSync(join(at.home, "moved")).sort(),
			"and so does what was looked through",
		).toEqual(["notes", "tmp"]);
	});

	it("follows no link inside it, for its bytes or its removal", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const elsewhere = join(at.home, "elsewhere");
		disk.mkdirSync(elsewhere);
		disk.writeFileSync(join(elsewhere, "theirs"), "not the hypha's\n");
		disk.symlinkSync(elsewhere, join(at.scratch, "tmp", "out"));
		disk.symlinkSync(join(elsewhere, "theirs"), join(at.scratch, "theirs"));

		const { lines } = await shed(at);

		expect(lines).toEqual([
			{
				kind: "scratch",
				path: at.scratch,
				did: "let go",
				bytes: 11,
				aside: [],
			},
		]);
		expect(disk.readdirSync(elsewhere), "what they led to stands").toEqual([
			"theirs",
		]);
	});

	it("is said gone where it goes while it is looked through", async () => {
		const at = machineThatListed();
		endedScratch(at);
		let looks = 0;

		const { lines, why } = await shed(at, {
			now: () => {
				looks += 1;
				if (looks === 2) disk.rmSync(at.scratch, { recursive: true });
				return 0;
			},
		});

		expect(lines).toEqual([{ kind: "scratch", path: at.scratch, did: "gone" }]);
		expect(why).toBeUndefined();
	});

	it("stays where its hypha's record stops saying it ended while it is looked through", async () => {
		const at = machineThatListed();
		endedScratch(at);
		let looks = 0;

		const { why } = await shed(at, {
			now: () => {
				looks += 1;
				if (looks === 2) recordSays(at, "active");
				return 0;
			},
		});

		expect(why).toBe("Its hypha's record here doesn't say it has ended.");
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where a session comes to sit in its hypha while it is looked through", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const seated = "Session s-2 of its hypha runs on this machine, or may.";
		let asked = 0;

		const { why } = await shed(at, {
			seated: () => {
				asked += 1;
				return asked === 1 ? undefined : seated;
			},
		});

		expect(why).toBe(seated);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("stays where its hypha's record opens with no fence", async () => {
		const at = machineThatListed();
		endedScratch(at);
		disk.writeFileSync(
			join(at.records, HYPHA, "README.md"),
			"status: concluded\n---\n",
		);

		const { why } = await shed(at);

		expect(why).toBe("Its hypha's record here doesn't say it has ended.");
	});

	it("lists again at the ask after one whose listing couldn't be written down", async () => {
		const at = machine();
		endedScratch(at);
		disk.mkdirSync(join(at.home, "state"));
		disk.writeFileSync(at.state, "a file where the record's folder would be\n");

		const first = await shed(at);
		disk.rmSync(at.state);
		const second = await shed(at);

		expect(first.why).toBe(FIRST);
		expect(second.lines.map((line) => line.did)).toEqual(["listed"]);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});
});
