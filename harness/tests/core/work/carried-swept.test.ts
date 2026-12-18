/**
 * The machine's sweep of the trees a carry brought whose sessions have
 * ended: it lists before it takes, takes a tree only once every
 * session its records name is over, nobody holds it or stands in it
 * and it holds nothing its remote lacks, by `git worktree remove`
 * unforced, and says each it keeps with why. One that holds work
 * goes with it put aside first, told in `carried-swept-keeps.test.ts`. Where a record, the
 * node's word or the hyphae's isn't read it takes none.
 */

import { readdirSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { git } from "../../support/git-fixture.ts";
import {
	A_DAY_ON,
	A_SEAT,
	carriedPassRig,
	carriedTree,
	checkout,
	facts,
	filed,
	hypha,
	hyphae,
	lineOf,
	listedThenDue,
	MADE,
	pass,
	ran,
	recordAt,
	records,
	root,
	SESSION,
	standing,
	stands,
} from "./support/carried-pass.ts";

carriedPassRig();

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

	it("stands a day on where the pass that would take it reads it afresh and it holds work written since its listing", async () => {
		const path = await carriedTree();
		await pass(MADE);
		writeFileSync(join(path, "notes.txt"), "half a thought\n");

		const { told } = await pass(A_DAY_ON);

		expect(lineOf(told, path)).toContain(
			"stays, since its work couldn't be put aside first, so it stands:",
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
