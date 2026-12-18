/**
 * How the machine's sweep of ended hyphae's trees asks its node, and
 * what it does for a presence file that reads as none: the node is
 * asked how sessions stand, as a sweep outside every hold is answered,
 * and a file that may be an unseen cell's keeps every tree unless the
 * node says it watched that file's session leave.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { LISTED_FIRST_MS } from "../../../../extensions/quest-workflow/sessions/ended-trees-swept.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	countedLine,
	liveWithATree,
	MADE,
	otherSocket,
	pass,
	READER,
	sealedWithATreeLeft,
	standing,
	TORN,
	tornFile,
	tornSight,
	WATCHED_END,
	workerSocket,
} from "../support/ended-trees.ts";
import { fixture } from "../support/sealed-trees.ts";

describe("the node and the cells present, as the sweep's pass over ended hyphae's trees reads them", () => {
	it("asks its node how sessions stand, by the system's reader at the worker socket, telling it the socket's realm, as a sweep outside every hold is answered", async () => {
		const { asked: released, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const { asked } = await pass(MADE + LISTED_FIRST_MS);

		expect(asked.map((ran) => ran.slice(0, 8))).toEqual([
			[
				READER,
				"stands",
				"--socket",
				workerSocket(),
				"--realm=work",
				"-o",
				"json",
				"--",
			],
		]);
		expect(
			asked[0]?.slice(8),
			"the ids asked of, so the ask is never of none",
		).toHaveLength(1);
		expect(released.map((input) => input.path)).toEqual([path]);
	});

	it("takes nothing, and says why in the reader's words, where its node doesn't say how sessions stand", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			fails: { code: 1, stderr: "this process runs in no hold here\n" },
		});

		expect(told).toEqual([
			`hypha trees: this machine took none, since its node gave no word of how sessions stand, and it alone says which cells live on other machines: the node at ${workerSocket()} didn't say how sessions stand (exit 1): this process runs in no hold here; a pass once its node gives that word judges them.`,
		]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes nothing, and asks no node, where the sweep's check says its word lets nothing go as it would be asked", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const heard = await pass(MADE + LISTED_FIRST_MS, {
			frees: () => "/run/other-worker.sock isn't a socket",
		});

		expect(heard.told).toEqual([
			"hypha trees: this machine took none, since its node gave no word of how sessions stand, and it alone says which cells live on other machines: the node's word lets nothing go here: /run/other-worker.sock isn't a socket; a pass once its node gives that word judges them.",
		]);
		expect(heard.asked).toEqual([]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes nothing where its runner hands it no check of how the node is asked", async () => {
		const { asked } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, { frees: undefined });

		expect(told).toHaveLength(1);
		expect(told[0]).toContain(
			"its runner handed in no check of how the node is asked",
		);
		expect(asked).toEqual([]);
	});

	it.each([
		{ node: "says its session runs", stands: { [TORN]: { is: "runs" } } },
		{ node: "knows nothing of its session", stands: {} },
		{
			node: "notes its session's end by fewer rules than one that watched it leave",
			stands: { [TORN]: { is: "ended", by: ["seat"] } },
		},
	])(
		"keeps every tree, naming the file, where a presence file won't parse and its node $node",
		async ({ stands }) => {
			const { asked, path } = await sealedWithATreeLeft();
			await pass(MADE);

			const heard = await pass(MADE + LISTED_FIRST_MS, {
				sight: tornSight(),
				stands,
			});

			expect(heard.told).toEqual([
				`hypha trees: this machine took none, since the presence file ${tornFile()} holds no presence a reader here reads and its node doesn't say its session ended, so a cell that extends a hypha may stand unseen; a pass once that file reads or is removed, or its session is known ended, judges them.`,
			]);
			expect(heard.asked[0]?.slice(8)).toContain(TORN);
			expect(asked).toEqual([]);
			expect(standing(path)).toBe("stands");
		},
	);

	it("keeps every tree where a presence file that won't parse is named for no session's id, asks no node of it, and offers no session's end as what lifts it", async () => {
		const { asked } = await sealedWithATreeLeft();
		const odd = join(fixture.root, "presence", "--socket=mine.json");
		await pass(MADE);

		const heard = await pass(MADE + LISTED_FIRST_MS, {
			sight: { unread: () => [odd] },
		});

		expect(heard.told).toEqual([
			`hypha trees: this machine took none, since the presence file ${odd} holds no presence a reader here reads and is named for no session's id, so no node is asked whether its cell ended, so a cell that extends a hypha may stand unseen; a pass once that file reads or is removed judges them.`,
		]);
		expect(heard.asked[0]?.slice(8)).toHaveLength(1);
		expect(asked).toEqual([]);
	});

	it("keeps every tree for the one presence file whose session isn't known ended, where another's is", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		const left = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
		const gone = join(fixture.root, "presence", `${left}.json`);
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			sight: { unread: () => [gone, tornFile()] },
			stands: { [left]: WATCHED_END },
		});

		expect(told).toEqual([
			`hypha trees: this machine took none, since the presence file ${tornFile()} holds no presence a reader here reads and its node doesn't say its session ended, so a cell that extends a hypha may stand unseen; a pass once that file reads or is removed, or its session is known ended, judges them.`,
		]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it.each([
		{
			other: "knows nothing of it",
			elsewhere: {},
			goes: "gone",
		},
		{
			other: "says it runs",
			elsewhere: { [TORN]: { is: "runs" } },
			goes: "stands",
		},
	])(
		"on a machine of two realms, where one node watched a torn file's session leave and the other $other, the tree $goes",
		async ({ elsewhere, goes }) => {
			const { path } = await sealedWithATreeLeft();
			const two = {
				sight: tornSight(),
				stands: { [TORN]: WATCHED_END },
				elsewhere,
			};
			await pass(MADE, two);

			const { asked } = await pass(MADE + LISTED_FIRST_MS, two);

			expect(asked.map((ran) => ran[3]).sort()).toEqual(
				[otherSocket(), workerSocket()].sort(),
			);
			expect(standing(path)).toBe(goes);
		},
	);

	it("counts the presence files that won't parse beside the first, where there are more", async () => {
		await sealedWithATreeLeft();
		const other = join(fixture.root, "presence", "other.json");

		const { told } = await pass(MADE, {
			sight: { unread: () => [tornFile(), other] },
		});

		expect(told).toEqual([
			`hypha trees: this machine took none, since the presence file ${tornFile()} holds no presence a reader here reads and its node doesn't say its session ended, and 1 more reads so, so a cell that extends a hypha may stand unseen; a pass once those files read or are removed, or their sessions are known ended, judges them.`,
		]);
	});

	it("releases past a presence file that won't parse once its node says it watched that session leave", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		const ended = { sight: tornSight(), stands: { [TORN]: WATCHED_END } };
		await pass(MADE, ended);

		await pass(MADE + LISTED_FIRST_MS, ended);

		expect(asked.map((input) => input.path)).toEqual([path]);
		expect(standing(path)).toBe("gone");
	});

	it("reads which presence files won't parse from the folders of the cells present, a file that reads not among them", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
		const folder = join(stateDir("mesh-workflow"), "presence");
		mkdirSync(folder, { recursive: true });
		const whole = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
		writeFileSync(
			join(folder, `${whole}.json`),
			JSON.stringify({ session: whole, addresses: [], groups: [] }),
		);
		const mesh = { sight: { presences: undefined, unread: undefined } };
		await pass(MADE, mesh);
		writeFileSync(join(folder, `${TORN}.json`), '{ "session": ');

		const torn = await pass(MADE + LISTED_FIRST_MS, mesh);
		rmSync(join(folder, `${TORN}.json`));
		await pass(MADE + LISTED_FIRST_MS, mesh);

		expect(torn.told).toHaveLength(1);
		expect(torn.told[0]).toContain(
			`the presence file ${join(folder, `${TORN}.json`)} holds no presence`,
		);
		expect(torn.asked[0]?.slice(8)).toEqual(expect.arrayContaining([TORN]));
		expect(torn.asked[0]?.slice(8)).not.toContain(whole);
		expect(asked.map((input) => input.path)).toEqual([path]);
	});

	it("counts a presence file as read only by what it holds itself, so one holding another session's presence vouches for no torn file of that session's", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
		const folder = join(stateDir("mesh-workflow"), "presence");
		mkdirSync(folder, { recursive: true });
		const left = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
		writeFileSync(join(folder, `${TORN}.json`), '{ "session": ');
		writeFileSync(
			join(folder, `${left}.json`),
			JSON.stringify({ session: TORN, addresses: [], groups: [] }),
		);
		const mesh = {
			sight: { presences: undefined, unread: undefined },
			stands: { [left]: WATCHED_END },
		};
		await pass(MADE, mesh);

		const { told } = await pass(MADE + LISTED_FIRST_MS, mesh);

		expect(told).toHaveLength(1);
		expect(told[0]).toContain(
			`the presence file ${join(folder, `${TORN}.json`)} holds no presence`,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("reads a presence file that holds another session's presence as holding none of the session it is named for", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
		const folder = join(stateDir("mesh-workflow"), "presence");
		mkdirSync(folder, { recursive: true });
		const named = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
		writeFileSync(
			join(folder, `${named}.json`),
			JSON.stringify({ session: TORN, addresses: [], groups: [] }),
		);
		const mesh = { sight: { presences: undefined, unread: undefined } };
		await pass(MADE, mesh);

		const heard = await pass(MADE + LISTED_FIRST_MS, mesh);

		expect(heard.told).toHaveLength(1);
		expect(heard.told[0]).toContain(
			`the presence file ${join(folder, `${named}.json`)} holds no presence`,
		);
		expect(heard.asked[0]?.slice(8)).toContain(named);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it.each([
		{ cells: [{ quest: "QEST-20261101-OTHERS" }], says: "1 cell" },
		{
			cells: [{ quest: "QEST-20261101-OTHERS" }, { addresses: ["TERNAA"] }],
			says: "2 cells",
		},
	])(
		"ends on how many cells it read present on its mesh, as $says",
		async ({ cells, says }) => {
			await sealedWithATreeLeft();

			const { told } = await pass(MADE, { sight: { presences: () => cells } });

			expect(told.at(-1)).toBe(countedLine(1, 0, cells.length));
			expect(told.at(-1)).toContain(`with ${says} read present on its mesh`);
		},
	);

	it("says how many cells it read present where it holds no such tree", async () => {
		await liveWithATree();

		const { told } = await pass(MADE);

		expect(told).toEqual([
			"hypha trees: this machine holds no tree of a hypha that is sealed or has had no live cell for seven days, with 0 cells read present on its mesh.",
		]);
	});
});
