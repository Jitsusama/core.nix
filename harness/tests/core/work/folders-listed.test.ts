/**
 * The listing of every folder where the broker cuts its trees: a line
 * a folder, with its holder by kind, spent or why it stays in a
 * sweep's words, and its bytes, under a time bound, ending on what it
 * did not reach and taking nothing.
 */

import {
	linkSync,
	lstatSync,
	mkdirSync,
	realpathSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { beforeEach, expect, it } from "vitest";
import {
	type FoldersAsk,
	foldersListed,
} from "../../../lib/core/work/folders-listed.ts";
import { bytesOf } from "../../../lib/core/work/set-aside/folders.ts";
import { writeTakenNote } from "../../../lib/core/work/tree-taken-file.ts";
import { namesUnder, scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("folders-listed-");
// As the disk resolves it, which is how a listing names each folder.
let dir = "";
beforeEach(() => {
	dir = realpathSync(scratch());
});

/** A folder named `name` under the trees, holding `files` files of 5,000 bytes. */
function tree(name: string, files = 1): string {
	const path = join(dir, name);
	mkdirSync(path, { recursive: true });
	for (let file = 0; file < files; file++) {
		writeFileSync(join(path, `${file}.txt`), "x".repeat(5000));
	}
	return path;
}

/** What a listing is asked where every reading was had and nothing holds any tree. */
function ask(more: Partial<FoldersAsk> = {}): FoldersAsk {
	return {
		dir,
		recorded: [],
		held: [],
		claimedBy: new Map(),
		said: { at: "2026-12-16T16:42:30.806Z", end: "ran", kept: [] },
		cloned: false,
		withinMs: 60_000,
		...more,
	};
}

/** The fields of the line for the folder named `name`, its path left off. */
function fieldsOf(lines: readonly string[], name: string): string[] {
	const line = lines.find((one) => one.startsWith(`${join(dir, name)}\t`));
	return line?.split("\t").slice(1) ?? [`no line for ${name}`];
}

it("lists every folder a line, by path, and no entry that is no folder", () => {
	tree("worktree-b");
	tree("worktree-a");
	tree("laid-by-hand");
	writeFileSync(join(dir, "a-file"), "no folder");
	const room = (name: string) =>
		bytesOf(lstatSync(join(dir, name))) +
		bytesOf(lstatSync(join(dir, name, "0.txt")));
	const all = room("laid-by-hand") + room("worktree-a") + room("worktree-b");

	const listed = foldersListed(ask());

	expect(
		listed.lines.map((line) => line.split("\t")[0]),
		"the folders listed, in order",
	).toEqual([
		join(dir, "laid-by-hand"),
		join(dir, "worktree-a"),
		join(dir, "worktree-b"),
	]);
	expect(listed.ending, "the line it ends on").toBe(
		`Listed 3 folders under ${dir} and took nothing: 3 sized whole. 1 entry there is no folder, and isn't listed. The bytes counted, by holder: no holder, 3 folders, ${all} bytes. Why a folder stays is the word of the sweep that began 2026-12-16T16:42:30.806Z, whose end was "ran". 3 folders read unjudged: the last sweep named them among no tree it kept. It reached everything it reads.`,
	);
});

it("lists the largest folder first, one it reached no bytes of last, and ends on the bytes counted by holder kind", () => {
	const small = tree("a-small");
	const large = tree("b-large", 4);
	const held = tree("c-held", 2);
	const claimed = tree("d-claimed", 3);
	const bytes = (name: string) =>
		Number(/^(\d+) bytes$/.exec(fieldsOf(whole.lines, name)[2] ?? "")?.[1]);
	// A clock a millisecond on at each look: twelve looks size the three
	// folders no live session holds, and stop at the one that does.
	let looks = 0;

	const whole = foldersListed(
		ask({
			recorded: [small, large, held],
			held: [held],
			claimedBy: new Map([
				[claimed, ["QEST-1"]],
				[large, ["QEST-2"]],
			]),
		}),
	);
	const short = foldersListed(
		ask({
			recorded: [small, large, held],
			held: [held],
			withinMs: 12,
			clock: () => looks++,
		}),
	);

	expect(
		whole.lines.map((line) => line.split("\t")[0]),
		"the folders, the largest first",
	).toEqual([large, claimed, held, small]);
	expect(whole.ending, "the line it ends on").toContain(
		` The bytes counted, by holder: a parked record and a hypha's claim, 1 folder, ${bytes("b-large")} bytes; a hypha's claim, 1 folder, ${bytes("d-claimed")} bytes; a live session, 1 folder, ${bytes("c-held")} bytes; a parked record, 1 folder, ${bytes("a-small")} bytes.`,
	);
	expect(
		short.lines.map((line) => line.split("\t")[0]),
		"the folders, the one it reached no bytes of last",
	).toEqual([large, claimed, small, held]);
});

it("says who holds each folder by kind, naming the hyphae that claim one", () => {
	const live = tree("worktree-live");
	const parked = tree("worktree-parked");
	const claimed = tree("worktree-claimed");
	const both = tree("worktree-both");
	tree("worktree-loose");

	const { lines } = foldersListed(
		ask({
			recorded: [live, parked, both],
			held: [live],
			// A claim may name the checkout inside a tree's folder.
			claimedBy: new Map([
				[join(claimed, "src"), ["QEST-2"]],
				[both, ["QEST-2", "QEST-1"]],
			]),
		}),
	);

	expect(
		[
			"worktree-live",
			"worktree-parked",
			"worktree-claimed",
			"worktree-both",
			"worktree-loose",
		].map((name) => fieldsOf(lines, name)[0]),
		"each folder's holder",
	).toEqual([
		"a live session",
		"a parked record",
		"a hypha's claim (QEST-2)",
		"a parked record and a hypha's claim (QEST-1, QEST-2)",
		"nothing",
	]);
});

it("says spent or why it stays in a sweep's words, and unjudged where a sweep said neither", () => {
	const kept = tree("worktree-kept");
	tree("worktree-unsaid");
	tree("worktree-moved.going-0a1b2c3d");
	const again = tree("worktree-made-again", 0);
	writeTakenNote(again, {
		at: "2026-12-15T03:00:00.000Z",
		tree: again,
		sessions: ["a-session"],
		words: ["its work is on its branch"],
	});

	const { lines } = foldersListed(
		ask({
			said: {
				at: "2026-12-16T16:42:30.806Z",
				end: "ran",
				kept: [
					{
						path: kept,
						why: "it has uncommitted changes,\nwhich exist nowhere else",
					},
				],
			},
		}),
	);

	expect(
		[
			"worktree-kept",
			"worktree-unsaid",
			"worktree-moved.going-0a1b2c3d",
			"worktree-made-again",
		].map((name) => fieldsOf(lines, name)[1]),
		"each folder's word from a sweep",
	).toEqual([
		"stays: it has uncommitted changes, which exist nowhere else",
		"unjudged",
		"spent: a sweep moved it aside to remove it, and the removal stopped part way",
		"spent: a sweep took the tree that stood here, and made the folder again at 2026-12-15T03:00:00.000Z for the sessions parked in it",
	]);
});

it("counts a folder's bytes as du does, a file with two names once", () => {
	const path = tree("worktree-a");
	linkSync(join(path, "0.txt"), join(path, "the-same-file"));
	mkdirSync(join(path, "deeper"));
	writeFileSync(join(path, "deeper", "more"), "y".repeat(9000));
	const room = (...names: string[]) => bytesOf(lstatSync(join(path, ...names)));

	const { lines } = foldersListed(ask());

	expect(fieldsOf(lines, "worktree-a")[2], "its bytes").toBe(
		`${room() + room("0.txt") + room("deeper") + room("deeper", "more")} bytes`,
	);
});

it("says a size is at most that on a disk where a cloned file counts whole each time", () => {
	tree("worktree-a");

	const { lines } = foldersListed(ask({ cloned: true }));

	expect(fieldsOf(lines, "worktree-a")[2] ?? "", "its bytes").toMatch(
		/^\d+ bytes, at most: a cloned file counts whole each time$/,
	);
});

it("sizes the folders nothing holds first, and stops at its time with a line for each it did not reach", () => {
	const held = tree("a-held");
	tree("b-loose");
	// A clock that goes a millisecond on at each look.
	let looks = 0;

	const listed = foldersListed(
		ask({
			recorded: [held],
			held: [held],
			withinMs: 3,
			clock: () => looks++,
		}),
	);

	expect(
		["a-held", "b-loose"].map((name) => fieldsOf(listed.lines, name)[2]),
		"each folder's bytes",
	).toEqual(["bytes not reached", expect.stringMatching(/^\d+ bytes$/)]);
	expect(listed.ending, "the line it ends on").toContain(
		"It did not reach: any bytes of 1 folder within its 0 s, so ask again with longer for those.",
	);
});

it("says how far it counted a folder its time ran out in", () => {
	tree("worktree-a", 3);
	let looks = 0;

	const listed = foldersListed(ask({ withinMs: 4, clock: () => looks++ }));

	const counted = /^(\d+) bytes counted as its time ran out$/.exec(
		fieldsOf(listed.lines, "worktree-a")[2] ?? "",
	);
	expect(Number(counted?.[1]), "the bytes it had counted").toBeGreaterThan(0);
	expect(listed.ending, "the line it ends on").toContain(
		"It did not reach: all the bytes of 1 folder within its 0 s",
	);
});

it("ends on each reading it did not have, calling no folder held by nothing on a guess", () => {
	tree("worktree-a");

	const listed = foldersListed(
		ask({
			recorded: "the records folder refused its listing",
			held: "the records folder refused its listing",
			claimedBy: "a realm's quests can't be listed",
			said: "ENOENT: no such file",
		}),
	);

	expect(fieldsOf(listed.lines, "worktree-a").slice(0, 2)).toEqual([
		"not known",
		"unjudged",
	]);
	expect(listed.ending, "why it reads unjudged, said once").toContain(
		" 1 folder reads unjudged: the last sweep's file of what it kept wasn't read.",
	);
	expect(listed.ending, "the line it ends on").toContain(
		"It did not reach: the broker's records (the records folder refused its listing), so no holder is known; the hyphae's claims (a realm's quests can't be listed), so a folder a hypha claims doesn't say so; a sweep's file of what it kept (ENOENT: no such file).",
	);
});

it("lists and takes nothing: every entry stands as it did", () => {
	const kept = tree("worktree-kept", 2);
	tree("worktree-moved.going-0a1b2c3d");
	const before = namesUnder(dir);

	const listed = foldersListed(ask({ recorded: [kept] }));

	expect(listed.lines, "a line for each folder").toHaveLength(2);
	expect(namesUnder(dir), "what the trees' folder holds after").toEqual(before);
});

it("says which rule kept a folder a sweep's memories hold, when it judged it, and why where one was kept", () => {
	const idle = tree("worktree-idle");
	const ended = tree("worktree-ended");
	const both = tree("worktree-both");

	const { lines } = foldersListed(
		ask({
			said: {
				at: "2026-12-16T16:42:30.806Z",
				end: "ran",
				kept: [{ path: both, why: "something still holds it" }],
			},
			remembered: [
				{
					path: idle,
					by: "the idle rule",
					at: Date.parse("2026-12-15T03:00:00.000Z"),
				},
				{
					path: ended,
					by: "the ended rule",
					at: Date.parse("2026-12-14T09:30:00.000Z"),
					why: "no branch or tag holds the commit it sits at",
				},
				// The last run's own word of a tree goes before a memory's.
				{
					path: both,
					by: "the idle rule",
					at: Date.parse("2026-12-15T03:00:00.000Z"),
				},
			],
		}),
	);

	expect(
		["worktree-idle", "worktree-ended", "worktree-both"].map(
			(name) => fieldsOf(lines, name)[1],
		),
		"each folder's word from a sweep",
	).toEqual([
		"stays by the idle rule, judged 2026-12-15T03:00:00.000Z, which kept no why",
		"stays by the ended rule, judged 2026-12-14T09:30:00.000Z: no branch or tag holds the commit it sits at",
		"stays: something still holds it",
	]);
});

it("says when each folder was made and its record last used, or that no record names it", () => {
	const recorded = tree("worktree-recorded");
	tree("laid-by-hand");
	// As the disk says it, where it keeps the time a folder was made.
	const made = (name: string): string => {
		const at = lstatSync(join(dir, name)).birthtimeMs;
		return at > 0
			? `made ${new Date(at).toISOString()}`
			: "made at a time its disk doesn't keep";
	};

	const { lines } = foldersListed(
		ask({
			recorded: [recorded],
			usedAt: new Map([[recorded, Date.parse("2026-12-16T10:00:00.000Z")]]),
		}),
	);

	expect(
		["worktree-recorded", "laid-by-hand"].map(
			(name) => fieldsOf(lines, name)[3],
		),
		"each folder's times",
	).toEqual([
		`${made("worktree-recorded")}; record last used 2026-12-16T10:00:00.000Z`,
		`${made("laid-by-hand")}; no record`,
	]);
});

it("says the newest write under a folder it sized whole, and that it reached none where it didn't", () => {
	const path = tree("worktree-a");
	const late = new Date("2030-01-02T03:04:05.000Z");
	utimesSync(join(path, "0.txt"), late, late);

	const whole = foldersListed(ask());
	let looks = 0;
	const short = foldersListed(ask({ withinMs: 0, clock: () => looks++ }));

	expect(fieldsOf(whole.lines, "worktree-a")[4], "sized whole").toBe(
		"newest write 2030-01-02T03:04:05.000Z",
	);
	expect(fieldsOf(short.lines, "worktree-a")[4], "not reached").toBe(
		"newest write not reached",
	);
});

it("says a folder was written over an hour after its record's last use where no session seen running holds it", () => {
	const names = ["a-left", "b-live", "c-fresh", "d-loose"];
	const [left, live, fresh] = names.map((name) => tree(name));
	const used = Date.parse("2030-01-02T00:00:00.000Z");
	const written = (name: string, at: string) =>
		utimesSync(join(dir, name, "0.txt"), new Date(at), new Date(at));
	written("a-left", "2030-01-02T10:15:00.000Z");
	written("b-live", "2030-01-02T10:15:00.000Z");
	written("c-fresh", "2030-01-02T01:00:00.000Z");
	written("d-loose", "2030-01-02T10:15:00.000Z");

	const { lines } = foldersListed(
		ask({
			recorded: [left, live, fresh].filter((one) => one !== undefined),
			held: live === undefined ? [] : [live],
			usedAt: new Map(
				[left, live, fresh].flatMap((one) =>
					one === undefined ? [] : [[one, used] as const],
				),
			),
		}),
	);

	expect(
		names.map((name) => fieldsOf(lines, name)[4]),
		"each folder's newest write",
	).toEqual([
		"newest write 2030-01-02T10:15:00.000Z, 10.3 h after its record's last use, and no session seen running holds it",
		"newest write 2030-01-02T10:15:00.000Z",
		"newest write 2030-01-02T01:00:00.000Z",
		"newest write 2030-01-02T10:15:00.000Z",
	]);
});

it("counts apart the bytes of build output: a target folder that says it is a cache, and none that doesn't", () => {
	const path = tree("worktree-a");
	const built = join(path, "crate", "target");
	mkdirSync(join(built, "debug"), { recursive: true });
	writeFileSync(
		join(built, "CACHEDIR.TAG"),
		"Signature: 8a477f597d28d172789f06886806bc55\n",
	);
	writeFileSync(join(built, "debug", "a-binary"), "x".repeat(20_000));
	// A folder of the work's own that happens to share the name.
	mkdirSync(join(path, "src", "target"), { recursive: true });
	writeFileSync(join(path, "src", "target", "mod.rs"), "x".repeat(5000));
	const room = (...under: string[]) =>
		bytesOf(lstatSync(join(built, ...under)));
	const output =
		room() + room("CACHEDIR.TAG") + room("debug") + room("debug", "a-binary");
	tree("worktree-plain");

	const { lines } = foldersListed(ask());

	const said = /^(\d+) bytes, (\d+) of them build output \(target\)$/.exec(
		fieldsOf(lines, "worktree-a")[2] ?? "",
	);
	expect(Number(said?.[2]), "the bytes of its build output").toBe(output);
	expect(
		Number(said?.[1]),
		"all its bytes, the output among them",
	).toBeGreaterThan(output + 5000);
	expect(fieldsOf(lines, "worktree-plain")[2], "a folder with none").toMatch(
		/^\d+ bytes$/,
	);
});
