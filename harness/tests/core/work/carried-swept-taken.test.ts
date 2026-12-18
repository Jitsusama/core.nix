/**
 * The machine's sweep of the trees a carry brought, at the take
 * itself: what a tree due to go is judged by once more as it goes,
 * and how its records read after a take that left it standing or a
 * pass that was stopped part way. Whose a tree is and who holds it
 * are told in `carried-swept.test.ts`, what git says of one in
 * `carried-swept-kept.test.ts`.
 */

import {
	copyFileSync,
	readFileSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { describe, expect, it } from "vitest";
import {
	EXIT_TIMED_OUT,
	type ExecResult,
	spawnExec,
} from "../../../lib/core/exec/index.ts";
import type { GiveBackGit } from "../../../lib/internal/quest/workspace/carried-here.ts";
import { CARRIED } from "../../../lib/internal/work-records.ts";
import { git } from "../../support/git-fixture.ts";
import {
	A_DAY_ON,
	carriedPassRig,
	carriedTree,
	filed,
	hypha,
	hyphae,
	lineOf,
	MADE,
	type Passed,
	pass,
	recordAt,
	root,
	SESSION,
	standing,
	stands,
	twinFiled,
} from "./support/carried-pass.ts";

carriedPassRig();

/**
 * The pass's git, with `first` asked before each call: what it
 * answers is the call's answer, and nothing lets the call run.
 */
function gitAfter(
	first: (args: readonly string[]) => ExecResult | undefined,
): GiveBackGit {
	const exec = spawnExec({ timeoutMs: 60_000 });
	return {
		exec: async (command, args) => first(args) ?? exec(command, args),
		fenced: false,
	};
}

/** Whether `args` ask git to remove a worktree. */
const removes = (args: readonly string[]): boolean =>
	args.includes("worktree") && args.includes("remove");

/** The record at `file` as it reads now. */
const read = (file: string): Record<string, unknown> =>
	JSON.parse(readFileSync(file, "utf8"));

/** What a pass wrote to the sweep's log, as each line's first key. */
const keys = (logged: readonly Record<string, unknown>[]): string[] =>
	logged.map((line) => Object.keys(line)[0] ?? "");

/**
 * A tree due to go and the pass that would take it, with `at` run at
 * each asking of who works in it, told which asking it is and where
 * the tree's record lies: the first is the pass's own judging, the
 * second the take's.
 */
async function dueWhileAsked(
	at: (asked: number, record: string) => void | Promise<void>,
): Promise<Passed & { path: string; record: string }> {
	const path = await carriedTree();
	const record = filed(path);
	await pass(MADE);
	let asked = 0;
	const passed = await pass(A_DAY_ON, {
		sight: {
			busy: async () => {
				asked += 1;
				await at(asked, record);
				return new Set();
			},
		},
	});
	return { path, record, ...passed };
}

describe("a carried tree due to go, judged once more as it goes", () => {
	it("stands where the node says its session runs again by then, though it said ended as the pass began", async () => {
		const path = await carriedTree();
		await pass(MADE);
		let asked = 0;

		const { told, logged } = await pass(A_DAY_ON, {
			sight: {
				busy: async () => {
					asked += 1;
					// The pass has read the node's word and judged the tree
					// by it: the session is carried back just then.
					if (asked === 1) stands.set(SESSION, "runs");
					return new Set();
				},
			},
		});

		expect(lineOf(told, path)).toContain(
			`stays, since the node says session ${SESSION} runs`,
		);
		expect(standing(path)).toBe("stands");
		expect(keys(logged)).toEqual(["carriedTreeAsked", "carriedTreeKept"]);
	});

	it("stands where a cell present runs as its session by then", async () => {
		const path = await carriedTree();
		await pass(MADE);
		let asked = 0;

		const { told } = await pass(A_DAY_ON, {
			sight: {
				busy: async () => {
					asked += 1;
					if (asked === 1) hyphae.present.add(SESSION);
					return new Set();
				},
			},
		});

		expect(lineOf(told, path)).toContain(
			`stays, since a cell present on this machine's mesh runs as session ${SESSION}`,
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where the node doesn't answer as it is about to go", async () => {
		const path = await carriedTree();
		await pass(MADE);
		let asked = 0;

		const { told } = await pass(A_DAY_ON, {
			node: async (sessions) => {
				asked += 1;
				return asked === 1
					? new Map(sessions.map((one) => [one, "ended" as const]))
					: "no socket answered";
			},
		});

		expect(lineOf(told, path)).toContain(
			"stays, since its node's word wasn't read again before its removal: no socket answered",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where its record was written after the pass began, before the take reached it", async () => {
		// As the pass first judges it, well before its take: an arrival
		// files the tree again, dated as it writes.
		const { path, told } = await dueWhileAsked(async (asked, record) => {
			if (asked !== 1) return;
			// A real pause is the point: the file's time must read later
			// than when the pass began, by the machine's clock.
			await wait(20);
			const now = new Date();
			utimesSync(record, now, now);
		});

		expect(lineOf(told, path)).toContain(
			"stays, since its records changed since the pass looked",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where a session asked for it, or filed it again, after the pass read its records", async () => {
		// The second asking is the take's own, its records read already:
		// a session files the tree again just then.
		const { path, record, told } = await dueWhileAsked((asked, at) => {
			if (asked !== 2) return;
			const later = new Date(Date.now() + 60_000);
			utimesSync(at, later, later);
		});

		expect(lineOf(told, path)).toContain(
			"stays, since its records changed since the pass looked",
		);
		expect(standing(path)).toBe("stands");
		expect(read(record).going, "the mark of its removal").toBeUndefined();
	});

	it("stands where no record of a carry's names it by then", async () => {
		const path = await carriedTree();
		const record = filed(path);
		await pass(MADE);

		const { told } = await pass(A_DAY_ON, {
			// Asked as the take reaches a tree, the pass's judging done.
			standsDownFor: async () => {
				rmSync(record, { force: true });
				return undefined;
			},
		});

		expect(lineOf(told, path)).toContain(
			"stays, since no record of a carry's names it any more",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where the work tool filed it under a name of its own too, whose sweep judges it", async () => {
		const path = await carriedTree();
		twinFiled(path);

		await pass(MADE);
		const { told, logged } = await pass(A_DAY_ON);

		expect(lineOf(told, path)).toContain(
			"stays, since the work tool filed it under a name of its own too",
		);
		expect(standing(path)).toBe("stands");
		expect(logged, "nothing was asked of it").toEqual([]);
	});

	it("stands where a second record of a carry's names it by another path", async () => {
		const path = await carriedTree();
		const linked = join(root, "by-a-link");
		symlinkSync(path, linked);
		writeFileSync(
			recordAt("carried-by-a-link"),
			JSON.stringify({
				identity: { key: "carried-by-a-link", shareable: false },
				path: linked,
				providerId: CARRIED,
				sessions: [SESSION],
			}),
		);

		await pass(MADE);
		const { told, logged } = await pass(A_DAY_ON);

		expect(told.join("\n")).toContain(
			"stays, since its records name it by more than one path",
		);
		expect(standing(path)).toBe("stands");
		expect(logged, "nothing was asked of it").toEqual([]);
	});
});

describe("a carried tree whose take left it standing", () => {
	it("reads in its record as it did before, naming its session, where git wouldn't remove it", async () => {
		const path = await carriedTree();
		const record = filed(path);
		await pass(MADE);

		const { told, logged } = await pass(A_DAY_ON, {
			sight: {
				git: gitAfter((args) =>
					removes(args)
						? { code: 128, stdout: "", stderr: "fatal: it is in use" }
						: undefined,
				),
			},
		});

		expect(lineOf(told, path)).toContain(
			"stays, since git wouldn't remove the worktree: fatal: it is in use",
		);
		expect(standing(path)).toBe("stands");
		expect(keys(logged)).toEqual(["carriedTreeAsked", "carriedTreeKept"]);
		expect(read(record)).toMatchObject({ sessions: [SESSION] });
		expect(read(record).going, "the mark of its removal").toBeUndefined();
	});

	it("says a git stopped as it removed it may have taken files, and puts its record back", async () => {
		const path = await carriedTree();
		const record = filed(path);
		await pass(MADE);

		const { told } = await pass(A_DAY_ON, {
			sight: {
				git: gitAfter((args) =>
					removes(args)
						? { code: EXIT_TIMED_OUT, stdout: "", stderr: "timed out" }
						: undefined,
				),
			},
		});

		expect(lineOf(told, path)).toContain(
			"stays, since git was stopped as it removed the worktree, so files of it may be gone",
		);
		expect(read(record)).toMatchObject({ sessions: [SESSION] });
		expect(read(record).going, "the mark of its removal").toBeUndefined();
	});

	it("stands where it holds work by the time its records are marked, and its record is put back", async () => {
		const path = await carriedTree();
		const record = filed(path);
		await pass(MADE);
		let tops = 0;

		const { told, logged } = await pass(A_DAY_ON, {
			sight: {
				git: gitAfter((args) => {
					// The third reading of the tree is the removal's own,
					// under its mark: a file is written just before it.
					if (args.includes("--show-toplevel")) {
						tops += 1;
						if (tops === 3) {
							writeFileSync(join(path, "notes.txt"), "half a thought\n");
						}
					}
					return undefined;
				}),
			},
		});

		expect(lineOf(told, path)).toContain(
			"stays, since its work couldn't be put aside first, so it stands:",
		);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
		expect(keys(logged)).toEqual(["carriedTreeAsked", "carriedTreeKept"]);
		expect(read(record)).toMatchObject({ sessions: [SESSION] });
		expect(read(record).going, "the mark of its removal").toBeUndefined();
	});

	it("is said released, and the trees after it go, where its hypha's Journey can't be written", async () => {
		const first = await carriedTree("app");
		const second = await carriedTree("lib");
		stands.set(SESSION, "carried");
		hyphae.naming.set(SESSION, [hypha("QEST-1", "is sealed")]);
		await pass(MADE);

		const { told } = await pass(A_DAY_ON, {
			journal: () => {
				throw new Error("Hypha directory does not exist");
			},
		});

		expect(standing(first)).toBe("gone");
		expect(standing(second)).toBe("gone");
		expect(told.filter((line) => line.endsWith(": released."))).toHaveLength(2);
		expect(told.join("\n")).toContain(
			"its release couldn't be written to the Journey of QEST-1: Hypha directory does not exist.",
		);
		expect(told.at(-1)).toContain("this pass released 2");
	});
});

describe("a carried tree a pass was stopped as it removed", () => {
	/** A mark a pass that runs no more left under this pass's lock. */
	const stoppedMark = () => ({
		at: MADE,
		by: { pid: 2 ** 22 - 3, startedAt: MADE },
		was: { owners: [], sessions: [SESSION] },
		lock: { path: join(root, "carried-trees.lock"), id: "1:1" },
	});

	/** File the tree at `path` as that pass left it: marked, naming no session. */
	function leftMarked(path: string): string {
		const record = filed(path);
		const { sessions: _, ...rest } = read(record);
		writeFileSync(record, JSON.stringify({ ...rest, going: stoppedMark() }));
		return record;
	}

	it("names its session again in its record, and is judged afresh, where it stands", async () => {
		const path = await carriedTree();
		const record = leftMarked(path);

		const { told } = await pass(MADE);

		expect(told.join("\n")).toContain(
			`carried tree ${path}: a pass was stopped as it removed this tree, so its records read again as they did before it, and it is judged afresh.`,
		);
		expect(read(record)).toMatchObject({ sessions: [SESSION] });
		expect(read(record).going, "the mark of its removal").toBeUndefined();
		expect(told.join("\n")).toContain("listed now and left standing");
	});

	it("has the index a keep of its work had staged put back, where the pass was stopped as it kept that work", async () => {
		const path = await carriedTree();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const own = (await git(path, "rev-parse", "--absolute-git-dir")).trim();
		// As a keep leaves a tree it was stopped in: a copy of its index
		// beside it, its work staged, and the lock its git held.
		copyFileSync(join(own, "index"), join(own, "index.before-aside"));
		await git(path, "add", "-A");
		writeFileSync(join(own, "index.lock"), "");
		leftMarked(path);

		const { told, logged } = await pass(MADE);

		expect(told.join("\n")).toContain(
			`carried tree ${path}: a pass was stopped as it removed this tree, so its records read again as they did before it, and it is judged afresh; the index a keep of its work had staged is put back as it was before that keep.`,
		);
		expect(logged[0]).toMatchObject({ carriedTreeMarkEnded: path });
		expect(logged[0]?.unstaged, "what the log says of its index").toContain(
			"is put back",
		);
		expect(
			await git(path, "--no-optional-locks", "status", "--porcelain"),
			"its work, as unstaged as it was",
		).toBe("?? notes.txt");
		expect(standing(join(own, "index.before-aside"))).toBe("gone");
		expect(standing(join(own, "index.lock"))).toBe("gone");
	});

	it("is forgotten where it has gone", async () => {
		const path = await carriedTree();
		const record = leftMarked(path);
		rmSync(path, { recursive: true });

		const { told } = await pass(MADE);

		expect(told.join("\n")).toContain(
			`carried tree ${path}: a pass was stopped as it removed this tree, which has gone, so its records are forgotten.`,
		);
		expect(standing(record)).toBe("gone");
	});

	it("is left marked by a pass asked only to list, which changes nothing", async () => {
		const path = await carriedTree();
		const record = leftMarked(path);
		const before = readFileSync(record, "utf8");

		const { told } = await pass(MADE, { listOnly: true });

		expect(lineOf(told, path)).toContain("a removal of it is under way");
		expect(readFileSync(record, "utf8")).toBe(before);
	});

	it("stays marked where the mark is another removal's, not this pass's", async () => {
		const path = await carriedTree();
		const record = filed(path, [SESSION], {
			going: {
				...stoppedMark(),
				lock: { path: join(root, "other"), id: "1:1" },
			},
		});

		const { told } = await pass(MADE);

		expect(lineOf(told, path)).toContain("a removal of it is under way");
		expect(read(record).going, "its mark").toBeDefined();
	});
});
