/**
 * The machine's sweep of the trees a carry brought whose sessions have
 * ended: it lists before it takes, takes a tree only once every
 * session its records name is over, nobody holds it or stands in it
 * and it holds nothing its remote lacks, by `git worktree remove`
 * unforced, and says each it keeps with why. Where a record, the
 * node's word or the hyphae's isn't read it takes none.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import {
	type CarriedAsking,
	type CarriedSight,
	carriedTreesPass,
	type HyphaeWord,
	type HyphaOfCarried,
} from "../../../lib/core/work/carried-swept.ts";
import { LISTED_FIRST_MS } from "../../../lib/core/work/listed-first.ts";
import type { Standing } from "../../../lib/core/work/node-stands.ts";
import { standsAs } from "../../../lib/internal/carry/stands-as.ts";
import type { NestedProcess } from "../../../lib/internal/process/nested.ts";
import { MACHINES_OWN } from "../../../lib/internal/process/pid-namespace.ts";
import type { TickFacts } from "../../../lib/internal/process-ticks.ts";
import { CARRIED } from "../../../lib/internal/work-records.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

/** The session each case's tree was carried for. */
const SESSION = "01a289a6-0000-7000-8000-000000000001";

/** When each case's first pass runs. */
const MADE = Date.parse("2026-12-18T12:00:00Z");

/** A day after it, when a tree listed then is due. */
const A_DAY_ON = MADE + LISTED_FIRST_MS;

/** A pid namespace of a seat, as a record names one. */
const A_SEAT = "pid:[4026532857]";

/** A commit's author, where a tree has none of its own. */
const AS = [
	"-c",
	"user.name=Test",
	"-c",
	"user.email=test@example.com",
	"-c",
	"commit.gpgsign=false",
];

let root = "";
let checkout = "";
let records = "";
/** How the node says each session stands; one unnamed stands `unknown`. */
let stands = new Map<string, Standing>();
/** What the hyphae say, as a case sets it. */
let hyphae = {
	naming: new Map<string, HyphaOfCarried[]>(),
	listing: new Map<string, HyphaOfCarried[]>(),
	present: new Set<string>(),
};
/** Each git the pass ran, as its words. */
let ran: string[][] = [];

beforeEach(async () => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "carried-swept-")));
	records = join(root, "cut");
	mkdirSync(records);
	checkout = await freshRepo("checkout");
	stands = new Map([[SESSION, "ended"]]);
	hyphae = { naming: new Map(), listing: new Map(), present: new Set() };
	ran = [];
});

afterEach(() => {
	disposeRepo(checkout);
	rmSync(root, { recursive: true, force: true });
});

/** Where a record of the tree at `path` is kept, under `key`. */
const recordAt = (key: string): string => join(records, `${key}.json`);

/**
 * File the tree at `path` as an arrival does: the carry's own, held by
 * `sessions` and no process, in the folder that stands there now, and
 * whatever `more` says besides.
 */
function filed(
	path: string,
	sessions: readonly string[] = [SESSION],
	more: Record<string, unknown> = {},
): string {
	const key = `carried-${basename(path)}`;
	writeFileSync(
		recordAt(key),
		JSON.stringify({
			identity: { key, shareable: false },
			path,
			providerId: CARRIED,
			sessions,
			arrived: { stood: standsAs(path), carries: ["a-carry"] },
			...more,
		}),
	);
	return recordAt(key);
}

/**
 * A worktree of the checkout at `name`, on a branch of that name its
 * remote holds, filed as carried.
 */
async function carriedTree(name = "app"): Promise<string> {
	const path = join(root, name);
	await git(checkout, "worktree", "add", "-q", "-b", name, path);
	await git(checkout, "update-ref", `refs/remotes/origin/${name}`, name);
	filed(path);
	return path;
}

/** The machine's own account of its processes, where only `running` run. */
function facts(
	running: readonly NestedProcess[] = [],
	whole = true,
): TickFacts {
	return {
		startedAt: async () => undefined,
		alive: () => false,
		pidSpace: () => MACHINES_OWN,
		nested: async () => ({
			began: Date.now() + 1,
			processes: running,
			whole,
		}),
	};
}

/** What one pass said and wrote. */
interface Passed {
	readonly told: string[];
	readonly logged: Record<string, unknown>[];
	readonly journaled: [string, string][];
}

/** One pass at `at`, asked as `more` says over a machine that reads whole. */
async function pass(
	at: number,
	more: Partial<CarriedAsking> & { sight?: CarriedSight } = {},
): Promise<Passed> {
	const told: string[] = [];
	const logged: Record<string, unknown>[] = [];
	const journaled: [string, string][] = [];
	const exec = spawnExec({ timeoutMs: 60_000 });
	const { sight, ...asked } = more;
	const said: HyphaeWord = {
		naming: (session) => hyphae.naming.get(session) ?? [],
		listing: (path) => hyphae.listing.get(path) ?? [],
		present: hyphae.present,
	};
	await carriedTreesPass({
		listOnly: false,
		tell: (line) => told.push(line),
		log: (line) => logged.push(line),
		journal: (dir, line) => journaled.push([dir, line]),
		node: async (sessions) =>
			new Map(sessions.map((one) => [one, stands.get(one) ?? "unknown"])),
		hyphae: async () => said,
		listedAt: join(root, "carried-trees-listed.json"),
		lockAt: join(root, "carried-trees.lock"),
		records,
		...asked,
		sight: {
			now: () => at,
			seesAll: async () => true,
			busy: async () => new Set(),
			facts: facts(),
			git: {
				exec: (command, args) => {
					ran.push([command, ...args]);
					return exec(command, args);
				},
				fenced: false,
			},
			...sight,
		},
	});
	return { told, logged, journaled };
}

/** A pass that lists, then one a day on that takes what it listed. */
async function listedThenDue(
	more: Partial<CarriedAsking> & { sight?: CarriedSight } = {},
): Promise<Passed> {
	await pass(MADE, more);
	return pass(A_DAY_ON, more);
}

/** Whether something stands at `path` or it is gone. */
const standing = (path: string): string =>
	existsSync(path) ? "stands" : "gone";

/** The line a pass said of the tree at `path`. */
const lineOf = (told: readonly string[], path: string): string =>
	told.find((line) => line.includes(path)) ?? "";

/** A hypha of a tree, ended where `ended` says why. */
const hypha = (id: string, ended?: string): HyphaOfCarried => ({
	id,
	dir: join(root, "hyphae", id),
	...(ended === undefined ? {} : { ended }),
});

describe("a tree a carry brought, at the machine's sweep", () => {
	it("is listed with its size and why it would go, and nothing changes, where only a list is asked", async () => {
		const path = await carriedTree();

		const { told } = await pass(A_DAY_ON, { listOnly: true });

		expect(lineOf(told, path)).toMatch(
			/would be released, by `git worktree remove` in its checkout, unforced, its branch left there, since every session its records name ended, by the node's word\.$/,
		);
		expect(told.at(-1)).toMatch(
			/holds 1 tree a carry brought, \d+ MB \(\d+ bytes\) counted: a pass would release 1, each a day after its first listing, and 0 stay/,
		);
		expect(standing(path)).toBe("stands");
		expect(readdirSync(records), "its record stands").toHaveLength(1);
		expect(standing(join(root, "carried-trees-listed.json"))).toBe("gone");
	});

	it("is written down and left standing by the pass that first lists it", async () => {
		const path = await carriedTree();

		const { told, logged } = await pass(MADE);

		expect(lineOf(told, path)).toContain("listed now and left standing");
		expect(standing(path)).toBe("stands");
		expect(logged).toEqual([]);
		expect(
			JSON.parse(readFileSync(join(root, "carried-trees-listed.json"), "utf8")),
		).toEqual({ [path]: MADE });
	});

	it("goes a day after its first listing, by an unforced worktree removal, its branch left in its checkout", async () => {
		const path = await carriedTree();
		hyphae.naming.set(SESSION, [hypha("QEST-1")]);

		const { told, logged, journaled } = await listedThenDue();

		expect(standing(path)).toBe("gone");
		expect(readdirSync(records), "its records").toEqual([]);
		expect(await git(checkout, "branch", "--list", "app")).toContain("app");
		expect(await git(checkout, "worktree", "list")).not.toContain(path);
		expect(lineOf(told, path)).toMatch(/: released\.$/);
		expect(told.at(-1)).toContain("this pass released 1, and 0 stay");
		expect(logged.map((line) => Object.keys(line)[0])).toEqual([
			"carriedTreeAsked",
			"carriedTreeReleased",
		]);
		expect(journaled).toEqual([
			[
				join(root, "hyphae", "QEST-1"),
				`The machine's sweep gave back the carried tree at ${path}, since every session its records name ended, by the node's word.`,
			],
		]);
		const removal = ran.find(
			(words) => words.includes("worktree") && words.includes("remove"),
		);
		expect(removal, "the git that removed it").toBeDefined();
		expect(ran.flat(), "no git was told to force").not.toEqual(
			expect.arrayContaining(["--force"]),
		);
		expect(ran.flat()).not.toContain("-f");
		expect(
			JSON.parse(readFileSync(join(root, "carried-trees-listed.json"), "utf8")),
		).toEqual({});
	});

	it("stands a day on where the pass that would take it reads it afresh and it holds work by then", async () => {
		const path = await carriedTree();
		await pass(MADE);
		writeFileSync(join(path, "notes.txt"), "half a thought\n");

		const { told } = await pass(A_DAY_ON);

		expect(lineOf(told, path)).toContain(
			"stays, since it holds uncommitted work",
		);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
	});

	it.each([
		["runs", "runs"],
		["parked", "is parked"],
	] as const)(
		"stands where the node says its session %s",
		async (word, said) => {
			const path = await carriedTree();
			stands.set(SESSION, word);
			// Even a hypha nobody will come back to frees no such session.
			hyphae.naming.set(SESSION, [hypha("QEST-1", "is sealed")]);

			const { told } = await listedThenDue();

			expect(lineOf(told, path)).toContain(
				`stays, since the node says session ${SESSION} ${said}.`,
			);
			expect(standing(path)).toBe("stands");
		},
	);

	it.each([
		["carried", `the node says session ${SESSION} was carried on from here`],
		["unknown", `the node says nothing of session ${SESSION}`],
	] as const)(
		"stands where the node says its session is %s and no hypha names it",
		async (word, said) => {
			const path = await carriedTree();
			stands.set(SESSION, word);

			const { told } = await listedThenDue();

			expect(lineOf(told, path)).toContain(
				`stays, since ${said}, and no hypha read here names it.`,
			);
			expect(standing(path)).toBe("stands");
		},
	);

	it("stands where the node says nothing of its session and a hypha that names it is not ended", async () => {
		const path = await carriedTree();
		stands.set(SESSION, "unknown");
		hyphae.naming.set(SESSION, [hypha("QEST-1", "is sealed"), hypha("QEST-2")]);

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"and its hypha QEST-2 has a cell present, or is neither sealed nor seven days without a live cell.",
		);
		expect(standing(path)).toBe("stands");
	});

	it.each(["carried", "unknown"] as const)(
		"goes where the node says its session is %s and every hypha that names it is one nobody will come back to",
		async (word) => {
			const path = await carriedTree();
			stands.set(SESSION, word);
			hyphae.naming.set(SESSION, [hypha("QEST-1", "is sealed")]);

			const { journaled } = await listedThenDue();

			expect(standing(path)).toBe("gone");
			expect(journaled[0]?.[1]).toContain(
				"is of a hypha nobody will come back to (QEST-1, which is sealed)",
			);
		},
	);

	it("stands where a cell present on the mesh runs as its session, whatever the node says", async () => {
		const path = await carriedTree();
		hyphae.present.add(SESSION);

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			`stays, since a cell present on this machine's mesh runs as session ${SESSION}.`,
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where a hypha that is not ended lists its folder among its trees", async () => {
		const path = await carriedTree();
		hyphae.listing.set(path, [hypha("QEST-3")]);

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"stays, since the hypha QEST-3 lists it among its trees",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where one of its records names a session that is not over", async () => {
		const path = await carriedTree();
		const other = "01a289a6-0000-7000-8000-000000000002";
		writeFileSync(
			recordAt("worktree-app"),
			JSON.stringify({
				identity: { key: "worktree-app", shareable: false },
				path,
				providerId: "git-worktree",
				sessions: [other],
			}),
		);
		stands.set(other, "runs");

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(`session ${other} runs`);
		expect(standing(path)).toBe("stands");
	});

	it("stands where its records name no session", async () => {
		const path = await carriedTree();
		filed(path, []);

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain("its records name no session");
		expect(standing(path)).toBe("stands");
	});

	it("asks neither the node nor the hyphae where no tree names a session, and says each tree", async () => {
		const path = await carriedTree();
		filed(path, []);
		const unasked = async (): Promise<never> => {
			throw new Error("asked, with no session to ask of");
		};

		const { told } = await pass(A_DAY_ON, { node: unasked, hyphae: unasked });

		expect(lineOf(told, path)).toContain("its records name no session");
	});

	it("asks the hyphae only once the node has answered how the sessions stand", async () => {
		await carriedTree();
		const order: string[] = [];

		await pass(A_DAY_ON, {
			node: async (sessions) => {
				order.push("node");
				return new Map(sessions.map((one) => [one, "ended" as const]));
			},
			hyphae: async () => {
				order.push("hyphae");
				return { naming: () => [], listing: () => [], present: new Set() };
			},
		});

		expect(order).toEqual(["node", "hyphae"]);
	});
});

describe("a carried tree whose sessions are over", () => {
	/** A holder row a seat's pi wrote, counted in its own namespace. */
	const holder = { pid: 2, startedAt: MADE, pidSpace: A_SEAT };

	it("goes where the holder its record names, counted in a namespace no longer seen, is proved gone by a whole listing", async () => {
		const path = await carriedTree();
		filed(path, [SESSION], { owners: [holder] });

		await listedThenDue();

		expect(standing(path)).toBe("gone");
	});

	it("stands where the listing that would prove its holder gone didn't see every process", async () => {
		const path = await carriedTree();
		filed(path, [SESSION], { owners: [holder] });

		const { told } = await listedThenDue({
			sight: { facts: facts([], false) },
		});

		expect(lineOf(told, path)).toContain(
			`stays, since a record of it names a holder, pid 2, counted in ${A_SEAT}, that can't be proved gone.`,
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where the holder its record names still runs in its namespace", async () => {
		const path = await carriedTree();
		filed(path, [SESSION], { owners: [holder] });
		const running = facts([{ ...holder, startTicks: 1 }]);

		const { told } = await listedThenDue({ sight: { facts: running } });

		expect(lineOf(told, path)).toContain("that still runs");
		expect(standing(path)).toBe("stands");
	});

	it("stands where a record names its holders in no way read here", async () => {
		const path = await carriedTree();
		filed(path, [SESSION], { owners: [{ pid: "two" }] });

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"names its holders in no way read here",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where a process or session works in it", async () => {
		const path = await carriedTree();

		const { told } = await listedThenDue({
			sight: { busy: async (paths) => new Set(paths) },
		});

		expect(lineOf(told, path)).toContain(
			"stays, since a process or session is using it",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where the machine can't say whether something works in it", async () => {
		const path = await carriedTree();

		const { told } = await listedThenDue({
			sight: { busy: async () => undefined },
		});

		expect(lineOf(told, path)).toContain(
			"this machine can't say whether something works in it",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stands where a session asked for it, or filed it again, after the pass read its records", async () => {
		const path = await carriedTree();
		const record = filed(path);
		await pass(MADE);
		let asked = 0;

		const { told } = await pass(A_DAY_ON, {
			sight: {
				busy: async () => {
					asked += 1;
					// The second asking is the take's own, its records read
					// already: a session files the tree again just then.
					if (asked === 2) {
						const later = new Date(Date.now() + 60_000);
						utimesSync(record, later, later);
					}
					return new Set();
				},
			},
		});

		expect(lineOf(told, path)).toContain(
			"stays, since its records changed since the pass looked",
		);
		expect(standing(path)).toBe("stands");
		expect(
			JSON.parse(readFileSync(record, "utf8")).going,
			"its record is marked",
		).toBeUndefined();
	});

	it("stands where a removal of it is under way", async () => {
		const path = await carriedTree();
		filed(path, [SESSION], {
			going: { at: MADE, by: { pid: 7, startedAt: MADE } },
		});

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain("a removal of it is under way");
		expect(standing(path)).toBe("stands");
	});

	it("stands where its record doesn't say an arrival made the folder that stands there", async () => {
		const path = await carriedTree();
		filed(path, [SESSION], { arrived: { carries: ["a-carry"] } });

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"its record doesn't say an arrival made the folder that stands there",
		);
		expect(standing(path)).toBe("stands");
	});
});

describe("a carried tree nobody holds, by what git says of it", () => {
	it.each([
		[
			"a commit on it that no remote's branch holds",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "a thought\n");
				await git(path, "add", "notes.txt");
				await git(path, ...AS, "commit", "-qm", "a thought");
			},
			"1 commit on it is on no remote",
		],
		[
			"a commit only a ref of its own holds",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "a thought\n");
				await git(path, "add", "notes.txt");
				await git(path, ...AS, "commit", "-qm", "a thought");
				await git(path, "update-ref", "refs/worktree/kept", "HEAD");
				await git(path, "reset", "-q", "--hard", "HEAD~1");
			},
			"1 commit on it is on no remote",
		],
		[
			"a file changed and not committed",
			async (path: string) => {
				const [name = ""] = (await git(path, "ls-files")).split("\n");
				writeFileSync(join(path, name), "changed\n");
			},
			"it holds uncommitted work",
		],
		[
			"a file never added",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "half a thought\n");
			},
			"it holds uncommitted work",
		],
		[
			"an edit to a file git is told to assume unchanged",
			async (path: string) => {
				const [name = ""] = (await git(path, "ls-files")).split("\n");
				await git(path, "update-index", "--assume-unchanged", name);
				writeFileSync(join(path, name), "changed\n");
			},
			"git is told to assume a file of it unchanged",
		],
		[
			"a rebase under way",
			async (path: string) => {
				const own = await git(path, "rev-parse", "--absolute-git-dir");
				mkdirSync(join(own.trim(), "rebase-merge"));
			},
			"its git folder holds rebase-merge",
		],
		[
			"files a history guard moved aside",
			async (path: string) => {
				const own = await git(path, "rev-parse", "--absolute-git-dir");
				mkdirSync(join(own.trim(), "kept-aside"));
			},
			"its git folder holds kept-aside",
		],
	])("stands where it holds %s", async (_what, make, why) => {
		const path = await carriedTree();
		await pass(MADE);
		await make(path);

		const { told, logged } = await pass(A_DAY_ON);

		expect(lineOf(told, path)).toContain(`stays, since ${why}`);
		expect(standing(path)).toBe("stands");
		expect(readdirSync(records), "its record stands").toHaveLength(1);
		expect(logged, "nothing was asked of it").toEqual([]);
	});

	it("stands where its store's settings would have git read its refs elsewhere, and no git reads it", async () => {
		const path = await carriedTree();
		await git(checkout, "config", "extensions.refStorage", "reftable");

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"stays, since no git of the sweep reads it:",
		);
		expect(ran, "no git of the pass's ran").toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("stands where it is a repository of its own, which this pass never removes whole", async () => {
		const path = join(root, "clone");
		await git(root, "clone", "-q", checkout, path);
		filed(path);

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"stays, since it is a repository of its own, not a worktree",
		);
		expect(standing(join(path, ".git"))).toBe("stands");
	});
});

describe("a machine whose reading isn't whole", () => {
	/** A due tree and the pass that would take it, asked as `more` says. */
	async function dueWith(
		more: Partial<CarriedAsking> & { sight?: CarriedSight },
	): Promise<{ path: string; told: string[] }> {
		const path = await carriedTree();
		await pass(MADE);
		const { told } = await pass(A_DAY_ON, more);
		return { path, told };
	}

	it("takes none where a record of the work tool's won't read", async () => {
		const path = await carriedTree();
		await pass(MADE);
		writeFileSync(recordAt("half-written"), '{"identity":');

		const { told } = await pass(A_DAY_ON);

		expect(told).toEqual([
			"carried trees: this machine took none, since the work tool's record half-written.json couldn't be read, and it may name a session on a tree; a pass once that record reads judges them.",
		]);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the node's word isn't read", async () => {
		const asked: string[] = [];
		const { path, told } = await dueWith({
			node: async () => "the node at its socket didn't answer",
			hyphae: async () => {
				asked.push("hyphae");
				return { naming: () => [], listing: () => [], present: new Set() };
			},
		});

		expect(told).toEqual([
			"carried trees: this machine took none, since its node's word wasn't read: the node at its socket didn't answer; a pass once the node answers judges them.",
		]);
		expect(asked, "the hyphae, asked though no node answered").toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the hyphae can't be read", async () => {
		const { path, told } = await dueWith({
			hyphae: async () => ({
				none: "a hypha was left out of the reading of the hyphae",
				once: "that is mended",
			}),
		});

		expect(told).toEqual([
			"carried trees: this machine took none, since a hypha was left out of the reading of the hyphae; a pass once that is mended judges them.",
		]);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the sweep doesn't see every process of the machine", async () => {
		const { path, told } = await dueWith({
			sight: { seesAll: async () => false },
		});

		expect(told[0]).toContain(
			"took none, since this sweep doesn't see every process of the machine",
		);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the list of what it would release can't be written", async () => {
		const path = await carriedTree();
		const listedAt = join(root, "a-folder");
		mkdirSync(listedAt);

		const { told } = await pass(A_DAY_ON, { listedAt });

		expect(told[0]).toContain(
			`took none, since the list of what it would release couldn't be written at ${listedAt}`,
		);
		expect(standing(path)).toBe("stands");
	});

	it("takes none while another pass of its kind holds its lock", async () => {
		const lockAt = join(root, "held.lock");
		writeFileSync(lockAt, `${process.pid}\n`);

		const { path, told } = await dueWith({ lockAt });

		expect(told.join("\n")).toContain(
			"another pass of this kind holds its lock",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stops where the sweep stands down, saying how many it left", async () => {
		const one = await carriedTree("one");
		const two = await carriedTree("two");
		await pass(MADE);
		let asked = 0;

		const { told } = await pass(A_DAY_ON, {
			standsDownFor: async () => {
				asked += 1;
				return asked > 1 ? "a switch that stands armed" : undefined;
			},
		});

		expect([standing(one), standing(two)].sort()).toEqual(["gone", "stands"]);
		expect(told.at(-1)).toBe(
			"carried trees: this machine stood down for a switch that stands armed with 1 tree still to release; a pass after it releases the rest.",
		);
	});

	it("says so where the machine holds no tree a carry brought", async () => {
		const { told } = await pass(MADE);

		expect(told).toEqual([
			"carried trees: this machine holds no tree a carry brought.",
		]);
	});
});
