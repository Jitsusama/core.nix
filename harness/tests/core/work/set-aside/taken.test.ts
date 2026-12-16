/**
 * What a sweep counts of the trees set aside whole, and which it takes
 * back: over worktrees real git cut and reclaim's own move set aside.
 */

import { randomBytes } from "node:crypto";
import {
	chmodSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { sweepSetAside } from "../../../../lib/core/work/set-aside/taken.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	aside,
	cutTree,
	DAY_MS,
	HOUR_MS,
	writtenLater,
} from "./support/cut-aside.ts";
import { ask, benches, outOf, PAST, there } from "./support/taking.ts";

const cut = benches();

it("counts nothing where no tree was ever set aside", async () => {
	const { at } = await cut();

	expect(await sweepSetAside(ask(at))).toEqual({
		folders: 0,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	// Counting makes no folder.
	expect(there(at.stranded)).toBe("gone");
	expect(there(at.keptOut)).toBe("gone");
});

it("counts the trees set aside, their files and their megabytes, taking none unpaced", async () => {
	const { at, tree } = await cut();
	// Bytes no disk packs smaller, so its megabytes are any disk's.
	writeFileSync(join(tree, "big.bin"), randomBytes(3 * 1024 * 1024));
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at, { takes: false }));

	expect(said).toEqual({
		folders: 1,
		files: 4,
		mb: 3,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	expect(there(stands)).toBe("there");
});

it("counts the trees to one bound between them and no further, and says they hold more", async () => {
	const { at, tree } = await cut();
	aside(at, tree);
	aside(at, await cutTree(at, "snapshot-b"));

	const said = await sweepSetAside(ask(at, { takes: false, most: 2 }));

	expect(said).toMatchObject({ folders: 2, more: true });
	expect(said.files).toBeLessThanOrEqual(2);
});

it("leaves a tree set aside under the days, and counts it as waiting", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const said = await sweepSetAside(
		ask(at, { now: Date.now() + (SWEEP_NUMBERS.setAsideDays - 1) * DAY_MS }),
	);

	expect(said).toMatchObject({ folders: 1, waiting: 1 });
	expect(said.took).toBeUndefined();
	expect(there(stands)).toBe("there");
});

it("takes a tree past the days that holds its checkout's files alone", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.took).toEqual([
		{
			path: stands,
			files: 3,
			mb: 0,
			why: `nothing written in it for ${SWEEP_NUMBERS.setAsideDays + 1} days, and it held only what its checkout wrote`,
		},
	]);
	expect(said.kept).toBeUndefined();
	expect(there(stands)).toBe("gone");
	// Nothing of it is left under another name, nothing was moved out,
	// and the take's mark and its own folder are gone.
	expect(readdirSync(at.stranded)).toEqual([]);
	expect(readdirSync(at.keptOut)).toEqual([]);
});

it("counts the days from the newest thing written in the tree", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "src/notes.md"), "written since\n", 3 * DAY_MS);
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said).toMatchObject({ folders: 1, waiting: 1 });
	expect(there(join(stands, "src/notes.md"))).toBe("there");
});

it("moves out every file that isn't its checkout's, says each by path, then takes the rest", async () => {
	const { at, tree } = await cut();
	// Written at once and never held; written late; changed late; and
	// committed late, on a detached head nothing else names.
	writtenLater(join(tree, "early.md"), "an agent's first file\n", 30_000);
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	writtenLater(join(tree, "README.md"), "changed and never committed\n");
	writtenLater(join(tree, "src/main.ts"), "committed later\n");
	await git(tree, "add", "src/main.ts");
	await git(tree, "commit", "-q", "-m", "work nothing else names");
	const stands = aside(at, tree);
	const out = outOf(at, stands);

	const said = await sweepSetAside(ask(at));

	expect(said.took).toEqual([
		{
			path: stands,
			files: 5,
			mb: 0,
			why: `nothing written in it for ${SWEEP_NUMBERS.setAsideDays + 1} days; 4 files that weren't its checkout's went to ${out} first`,
			keptOut: {
				at: out,
				files: 4,
				paths: ["README.md", "early.md", "notes.md", "src/main.ts"],
			},
		},
	]);
	expect(there(stands)).toBe("gone");
	expect(readdirSync(at.stranded)).toEqual([]);
	expect(readFileSync(join(out, "early.md"), "utf8")).toBe(
		"an agent's first file\n",
	);
	expect(readFileSync(join(out, "notes.md"), "utf8")).toBe(
		"written by a reader\n",
	);
	expect(readFileSync(join(out, "README.md"), "utf8")).toBe(
		"changed and never committed\n",
	);
	expect(readFileSync(join(out, "src/main.ts"), "utf8")).toBe(
		"committed later\n",
	);
	// The name of the repository it was cut from goes with them.
	expect(readFileSync(join(out, ".git-was"), "utf8")).toMatch(/^gitdir: /);
});

it("moves out everything written before a `.git` that was written again", async () => {
	const { at, tree } = await cut();
	writeFileSync(join(tree, "notes.md"), "days of work\n");
	const stands = aside(at, tree);
	// As `git worktree repair` leaves it, long after the work.
	const repaired = new Date(Date.now() + HOUR_MS);
	utimesSync(join(stands, ".git-was"), repaired, repaired);
	const out = outOf(at, stands);

	const said = await sweepSetAside(ask(at));

	expect(said.took?.[0]?.keptOut?.paths).toEqual([
		"README.md",
		"notes.md",
		"src/main.ts",
	]);
	expect(readFileSync(join(out, "notes.md"), "utf8")).toBe("days of work\n");
	expect(there(stands)).toBe("gone");
});

it("takes a tree by its dates alone where its repository is gone, and says so", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written late\n");
	const stands = aside(at, tree);
	rmSync(join(at.repo, ".git"), { recursive: true });

	const said = await sweepSetAside(ask(at));

	expect(said.took?.[0]).toMatchObject({
		unproven: true,
		keptOut: { files: 1, paths: ["notes.md"] },
	});
	expect(said.took?.[0]?.why).toMatch(
		/first, by its dates alone: no repository stood to read$/,
	);
	expect(there(stands)).toBe("gone");
});

it("names only the first paths moved out of a tree that held many, and counts the rest", async () => {
	const { at, tree } = await cut();
	const many = SWEEP_NUMBERS.keptOutPathsSaid + 5;
	for (let at = 0; at < many; at++) {
		writtenLater(join(tree, `build/out-${String(at).padStart(2, "0")}.o`), "o");
	}
	aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.took?.[0]?.keptOut).toMatchObject({ files: many, more: 5 });
	expect(said.took?.[0]?.keptOut?.paths).toHaveLength(
		SWEEP_NUMBERS.keptOutPathsSaid,
	);
});

it("counts what was moved out, and how long its oldest folder has stood, in every run after", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	aside(at, tree);

	// Eight days on and an hour, so the folder made in the first run has
	// stood eight whole days by both.
	const now = PAST() + HOUR_MS;
	const first = await sweepSetAside(ask(at, { now }));
	const second = await sweepSetAside(ask(at, { now }));

	// The file, by the take's own record of what it moved.
	const stands = {
		folders: 1,
		files: 1,
		mb: 0,
		oldestDays: SWEEP_NUMBERS.setAsideDays + 1,
	};
	expect(first.keptOut).toEqual(stands);
	expect(second).toEqual({
		folders: 0,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
		keptOut: stands,
	});
});

it("keeps a tree something works in, and one the machine can't speak for, moving nothing out", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	const stands = aside(at, tree);

	const busy = await sweepSetAside(
		ask(at, { busyAmong: async () => new Set([stands]) }),
	);
	const unsaid = await sweepSetAside(
		ask(at, { busyAmong: async () => undefined }),
	);
	const { busyAmong: _none, ...unasked } = ask(at);
	const never = await sweepSetAside(unasked);

	expect(busy.kept).toEqual([
		{ path: stands, why: "something works in it, so it stays for now" },
	]);
	expect(unsaid.kept?.[0]?.why).toMatch(/can't say whether something works/);
	expect(never.kept?.[0]?.why).toMatch(/can't say whether something works/);
	expect(there(join(stands, "notes.md"))).toBe("there");
	expect(readdirSync(at.keptOut)).toEqual([]);
});

it("asks whether something works in the tree itself, by its real path", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	const asked: string[][] = [];

	// Busy elsewhere, and in the folder the trees stand in: neither is it.
	const said = await sweepSetAside(
		ask(at, {
			busyAmong: async (paths) => {
				asked.push([...paths]);
				return new Set([at.stranded, at.repo]);
			},
		}),
	);

	// Before its read is acted on, and again before it goes.
	expect(asked).toEqual([[stands], [stands]]);
	expect(said.took).toHaveLength(1);
	expect(there(stands)).toBe("gone");
});

it.each([
	[
		"a file dated after its checkout's minutes came",
		(stands: string) => writtenLater(join(stands, "came.md"), "late\n"),
	],
	[
		"a file of its checkout's was written again",
		(stands: string) => writeFileSync(join(stands, "src/main.ts"), "another\n"),
	],
	[
		"a file of its checkout's went",
		(stands: string) => rmSync(join(stands, "src/main.ts")),
	],
])("keeps a tree where %s while it was read", async (_what, write) => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	let asked = 0;

	const said = await sweepSetAside(
		ask(at, {
			busyAmong: async () => {
				asked += 1;
				if (asked === 2) write(stands);
				return new Set<string>();
			},
		}),
	);

	expect(said.took).toBeUndefined();
	expect(said.kept?.[0]?.why).toBe(
		"something was written in it while it was read, so it stays for the next run",
	);
	expect(there(stands)).toBe("there");
});

it("keeps a tree a file was written in while it was read", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	const stands = aside(at, tree);
	let asked = 0;

	const said = await sweepSetAside(
		ask(at, {
			busyAmong: async () => {
				asked += 1;
				// By something that wrote and left, between the read and the removal.
				if (asked === 2) writeFileSync(join(stands, "came.md"), "just now\n");
				return new Set<string>();
			},
		}),
	);

	expect(said.took).toBeUndefined();
	expect(said.kept?.[0]?.why).toMatch(
		/^something was written in it while it was read, so it stays for the next run; the 1 file that wasn't its checkout's is at /,
	);
	expect(readFileSync(join(stands, "came.md"), "utf8")).toBe("just now\n");
	expect(there(join(stands, "src/main.ts"))).toBe("there");
});

it("keeps a tree something began to work in while it was read", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	let asked = 0;

	const said = await sweepSetAside(
		ask(at, {
			busyAmong: async () => {
				asked += 1;
				return new Set(asked === 2 ? [stands] : []);
			},
		}),
	);

	expect(said.kept?.[0]?.why).toBe(
		"something works in it, so it stays for now",
	);
	expect(there(stands)).toBe("there");
});

it("keeps whole a tree that can't be read as a checkout, and says why on one line", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	mkdirSync(join(stands, "x\npi-sweep: forged", ".git"), { recursive: true });

	const said = await sweepSetAside(ask(at));

	expect(said.took).toBeUndefined();
	expect(said.kept?.[0]?.path).toBe(stands);
	expect(said.kept?.[0]?.why).toMatch(
		/a repository of its own at x pi-sweep: forged\/\.git, .* so it stays whole$/,
	);
	expect(there(stands)).toBe("there");
});

it("keeps the rest of a tree where a file couldn't be moved out, replacing nothing that stood there", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "a.md"), "moves\n");
	writtenLater(join(tree, "notes.md"), "can't move\n");
	const stands = aside(at, tree);
	const out = outOf(at, stands);
	mkdirSync(out, { recursive: true });
	writeFileSync(join(out, "notes.md"), "kept out by an earlier run\n");

	const said = await sweepSetAside(ask(at));

	expect(said.took).toBeUndefined();
	expect(said.kept?.[0]?.why).toBe(
		`1 of 2 files that aren't its checkout's went to ${out}, but notes.md couldn't (something already stands at ${join(out, "notes.md")}), so the rest stays`,
	);
	expect(readFileSync(join(out, "notes.md"), "utf8")).toBe(
		"kept out by an earlier run\n",
	);
	expect(readFileSync(join(out, "a.md"), "utf8")).toBe("moves\n");
	expect(readFileSync(join(stands, "notes.md"), "utf8")).toBe("can't move\n");
	expect(there(join(stands, "src/main.ts"))).toBe("there");
});

it("takes up a move out that stopped at the next run, whatever the tree's dates say by then", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "a.md"), "moves\n");
	writtenLater(join(tree, "notes.md"), "moves second\n");
	const stands = aside(at, tree);
	const out = outOf(at, stands);
	mkdirSync(out, { recursive: true });
	writeFileSync(join(out, "notes.md"), "in the way\n");
	await sweepSetAside(ask(at));
	rmSync(join(out, "notes.md"));
	// As the move redated the folders it took from, were it a week on:
	// by its folders the tree was written in a minute ago.
	const now = PAST();
	const redated = new Date(now - 60_000);
	utimesSync(stands, redated, redated);
	utimesSync(join(stands, "src"), redated, redated);

	const said = await sweepSetAside(ask(at, { now }));

	expect(said.waiting).toBeUndefined();
	expect(said.took?.[0]?.why).toBe(
		`nothing written in it for ${SWEEP_NUMBERS.setAsideDays + 1} days; 1 file that wasn't its checkout's went to ${out} first`,
	);
	// Both files, by the two runs' records.
	expect(said.took?.[0]?.keptOut).toMatchObject({ files: 2 });
	expect(readFileSync(join(out, "notes.md"), "utf8")).toBe("moves second\n");
	expect(there(stands)).toBe("gone");
});

it("counts a tree's days again where a file was written in it since its move out began", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "a.md"), "moves\n");
	const stands = aside(at, tree);
	let asked = 0;
	// A first run moves a file out, then finds something working in it.
	await sweepSetAside(
		ask(at, {
			busyAmong: async () => {
				asked += 1;
				return new Set(asked === 2 ? [stands] : []);
			},
		}),
	);
	const now = PAST();
	writtenLater(join(stands, "new.md"), "since\n", now - Date.now() - 60_000);

	const said = await sweepSetAside(ask(at, { now }));

	expect(said).toMatchObject({ folders: 1, waiting: 1 });
	expect(said.took).toBeUndefined();
	expect(readFileSync(join(stands, "new.md"), "utf8")).toBe("since\n");
});

it("says where an earlier run moved a tree's files, of one it takes with none left to move", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "a.md"), "moves\n");
	const stands = aside(at, tree);
	const out = outOf(at, stands);
	let asked = 0;
	await sweepSetAside(
		ask(at, {
			busyAmong: async () => {
				asked += 1;
				return new Set(asked === 2 ? [stands] : []);
			},
		}),
	);

	const said = await sweepSetAside(ask(at));

	expect(said.took?.[0]).toMatchObject({
		why: `nothing written in it for ${SWEEP_NUMBERS.setAsideDays + 1} days; an earlier run moved what wasn't its checkout's to ${out}`,
		keptOut: { at: out, files: 1, paths: [] },
	});
	expect(there(stands)).toBe("gone");
});

it("keeps a tree holding something dated ahead of now, and says so", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "ahead.md"), "dated a month on\n", 30 * DAY_MS);
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.waiting).toBeUndefined();
	expect(said.kept).toEqual([
		{
			path: stands,
			why: "something in it is dated ahead of now, so its days can't be counted and it stays",
		},
	]);
});

it("walks through no link on the way to where a file is moved out", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "src/more.ts"), "late\n");
	const stands = aside(at, tree);
	const out = outOf(at, stands);
	const elsewhere = join(at.root, "elsewhere");
	mkdirSync(elsewhere);
	mkdirSync(out, { recursive: true });
	// As a link moved out earlier, as a link, would stand there.
	symlinkSync(elsewhere, join(out, "src"));

	const said = await sweepSetAside(ask(at));

	expect(said.kept?.[0]?.why).toMatch(
		/src\/more\.ts couldn't \(.*src is no folder of its own\), so the rest stays$/,
	);
	expect(readdirSync(elsewhere)).toEqual([]);
	expect(there(join(stands, "src/more.ts"))).toBe("there");
});

it("moves nothing out where the kept-out folder is a link, and makes nothing past it", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "late\n");
	const stands = aside(at, tree);
	const elsewhere = join(at.root, "elsewhere");
	mkdirSync(elsewhere);
	symlinkSync(elsewhere, at.keptOut);

	const said = await sweepSetAside(ask(at));

	expect(said.took).toBeUndefined();
	expect(said.stoodDownFor).toMatch(
		/^no mark of its take \(.*stranded-kept is no folder of its own\)$/,
	);
	expect(readdirSync(elsewhere)).toEqual([]);
	expect(there(join(stands, "notes.md"))).toBe("there");
});

it("moves a link out as a link, and leaves what it names alone", async () => {
	const { at, tree } = await cut();
	const outside = join(at.root, "outside");
	mkdirSync(outside);
	writeFileSync(join(outside, "theirs.md"), "not the tree's\n");
	symlinkSync(outside, join(tree, "linked"));
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.took?.[0]?.keptOut?.paths).toEqual(["linked"]);
	expect(
		lstatSync(join(outOf(at, stands), "linked")).isSymbolicLink()
			? "a link"
			: "no link",
	).toBe("a link");
	expect(readFileSync(join(outside, "theirs.md"), "utf8")).toBe(
		"not the tree's\n",
	);
	expect(there(stands)).toBe("gone");
});

it("leaves a removal that stopped part way in a folder of its own, which the next run finishes", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const first = await sweepSetAside(
		ask(at, {
			remove: async (path) => {
				// As `rm` leaves one it couldn't finish: part gone, the
				// `.git-was` that dated it among that part.
				rmSync(join(path, ".git-was"));
				throw new Error("rm timed out after 10 min, part removed");
			},
		}),
	);
	const going = join(at.keptOut, ".going");
	const left = readdirSync(going);
	const between = await sweepSetAside(ask(at, { takes: false }));
	const second = await sweepSetAside(ask(at));

	expect(first.kept?.[0]?.path).toBe(stands);
	expect(first.kept?.[0]?.why).toMatch(
		/^it couldn't be removed \(rm timed out after 10 min, part removed\); what is left of it is at .*\/\.going\/snapshot-a-[0-9a-f]{8}-[0-9a-f]{8}$/,
	);
	expect(readdirSync(at.stranded)).toEqual([]);
	expect(left).toHaveLength(1);
	// Still counted while it stands, and as nothing moved out.
	expect(between).toMatchObject({ folders: 1, files: 2 });
	expect(between.keptOut).toBeUndefined();
	expect(second.took).toEqual([
		{
			path: join(going, left[0] ?? ""),
			files: 2,
			mb: 0,
			why: "its removal had stopped part way",
		},
	]);
	expect(readdirSync(at.keptOut)).toEqual([]);
});

it("reads a tree whose own name ends as a half-removed one's might, and removes it unread never", async () => {
	const { at } = await cut();
	// Set aside as `snapshot-x.going-8HEX`, by a name its branch gave it.
	const tree = await cutTree(at, "snapshot-x.going");
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	const stands = aside(at, tree);

	const young = await sweepSetAside(ask(at, { now: Date.now() + DAY_MS }));
	const said = await sweepSetAside(ask(at));

	expect(young).toMatchObject({ folders: 1, waiting: 1 });
	expect(said.took?.[0]?.keptOut?.paths).toEqual(["notes.md"]);
	expect(readFileSync(join(outOf(at, stands), "notes.md"), "utf8")).toBe(
		"written by a reader\n",
	);
});

// Root reads what nobody may, so the case can't be laid for it.
it.skipIf(process.getuid?.() === 0)(
	"keeps a tree whose repository stands and couldn't be read, going by no dates",
	async () => {
		const { at, tree } = await cut();
		const stands = aside(at, tree);
		const objects = join(at.repo, ".git/objects");
		chmodSync(objects, 0o000);

		const said = await sweepSetAside(ask(at));
		chmodSync(objects, 0o755);

		expect(said.took).toBeUndefined();
		expect(said.kept?.[0]?.why).toMatch(
			/^the repository it was cut from couldn't be read \(.*\), so it stays$/,
		);
		expect(there(join(stands, "src/main.ts"))).toBe("there");
	},
);

it("counts by a walk what was moved out to a folder no take's record tells of", async () => {
	const { at } = await cut();
	const laid = join(at.keptOut, "snapshot-old-0a1b2c3d");
	mkdirSync(laid, { recursive: true });
	writeFileSync(join(laid, "notes.md"), "moved by an earlier hand\n");

	const said = await sweepSetAside(ask(at, { takes: false }));

	expect(said.keptOut).toMatchObject({ folders: 1, files: 1 });
});

it("counts and takes only folders of their own, never a link or a file beside them", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	const outside = join(at.root, "outside");
	mkdirSync(outside);
	writeFileSync(join(outside, "theirs.md"), "not a tree set aside\n");
	symlinkSync(outside, join(at.stranded, "linked"));
	writeFileSync(join(at.stranded, "a-file"), "nor this\n");

	const said = await sweepSetAside(ask(at));

	expect(said.folders).toBe(1);
	expect(said.took?.map((took) => took.path)).toEqual([stands]);
	expect(there(join(outside, "theirs.md"))).toBe("there");
	expect(there(join(at.stranded, "a-file"))).toBe("there");
});

it("takes nothing where its folder of trees set aside is a link", async () => {
	const { at, tree } = await cut();
	const real = join(at.root, "really-here");
	mkdirSync(real);
	const stands = aside({ ...at, stranded: real }, tree);
	symlinkSync(real, at.stranded);

	const said = await sweepSetAside(ask(at));

	expect(said.folders).toBe(0);
	expect(there(stands)).toBe("there");
});

// Root reads what nobody may, so the case can't be laid for it.
it.skipIf(process.getuid?.() === 0)(
	"says a tree it couldn't read, and leaves it",
	async () => {
		const { at, tree } = await cut();
		mkdirSync(join(tree, "locked"));
		writeFileSync(join(tree, "locked", "inside.md"), "unseen\n");
		const stands = aside(at, tree);
		chmodSync(join(stands, "locked"), 0o000);

		const said = await sweepSetAside(ask(at));
		chmodSync(join(stands, "locked"), 0o755);

		// Counted as a folder, and as holding more than could be counted.
		expect(said).toMatchObject({ folders: 1, more: true });
		expect(said.took).toBeUndefined();
		expect(said.kept?.[0]?.why).toMatch(
			/^it couldn't be read \(.*\), so it stays$/,
		);
		expect(there(join(stands, "locked", "inside.md"))).toBe("there");
	},
);
