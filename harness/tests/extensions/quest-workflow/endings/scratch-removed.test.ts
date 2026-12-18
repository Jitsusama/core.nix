/**
 * What a sealed quest does with its scratch folder, and says it did.
 *
 * A cache goes with its owner, not with its age, so conclude removes the
 * whole scratch folder and says how much that freed. One a process still
 * works in stays for the disk guard, and the answer says so. So does
 * one a carry from this machine is still owed a settle by: the record
 * that settle reads lies in it.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	scratchLeftElsewhere,
	scratchRemoved,
} from "../../../../extensions/quest-workflow/verbs/scratch-removal.ts";
import {
	type Handover,
	handoverOf,
	writeHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { leftUnsettled } from "../../../../lib/internal/carry/left-unsettled.ts";
import type { Measure } from "../../../../lib/internal/quest/workspace/footprint.ts";
import { cacheWorkspacesRoot } from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import type { QuestSession } from "../../../../lib/quest/types.ts";

const ID = "QEST-20261001-AAAAAA";

let root: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "scratch-removed-"));
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

const holds =
	(bytes: number, complete = true): Measure =>
	async () => ({ bytes, complete });

const nobody = () => [];

describe("scratchRemoved", () => {
	it("removes the scratch folder and says what it held", async () => {
		const dir = join(root, ID);
		mkdirSync(join(dir, "lab"), { recursive: true });
		writeFileSync(join(dir, "lab", "results.csv"), "x");

		const said = await scratchRemoved(
			ID,
			undefined,
			holds(2.5e9),
			root,
			nobody,
		);

		expect(existsSync(dir), `${dir} is removed`).toBe(false);
		expect(said).toBe("Removed its scratch folder, which held 2.5 GB.");
	});

	it("takes away the quest's name under the cache's own workspaces with it", async () => {
		const dir = join(root, ID);
		mkdirSync(dir);
		const named = join(cacheWorkspacesRoot(), ID);
		mkdirSync(cacheWorkspacesRoot(), { recursive: true });
		symlinkSync(dir, named);

		await scratchRemoved(ID, undefined, holds(1), root, nobody);

		expect(
			lstatSync(named, { throwIfNoEntry: false }),
			`${named} is taken away`,
		).toBeUndefined();
	});

	it("says it was cut short rather than giving a wrong figure", async () => {
		mkdirSync(join(root, ID));

		const said = await scratchRemoved(
			ID,
			undefined,
			holds(3e9, false),
			root,
			nobody,
		);

		expect(said).toContain("which held at least 3.0 GB");
	});

	it("leaves one a process still works in, for the disk guard", async () => {
		const dir = join(root, ID);
		mkdirSync(dir);

		const said = await scratchRemoved(ID, undefined, holds(1e9), root, () => [
			7,
		]);

		expect(existsSync(dir), `${dir} is kept`).toBe(true);
		expect(said).toContain(
			"since a process or a hosted conversation still works in it",
		);
	});

	describe("where temporary folders lie apart from the scratches", () => {
		const sealed: (
			quest: string,
			signal: undefined,
			measure: Measure,
			root: string,
			users: (dir: string) => number[],
			temps: string,
		) => Promise<string | undefined> = scratchRemoved;
		const sizes =
			(held: Record<string, number>): Measure =>
			async (path) =>
				path in held ? { bytes: held[path] ?? 0, complete: true } : undefined;

		it("removes the quest's temporary folder with its scratch, and counts what both held", async () => {
			const dir = join(root, "workspaces", ID);
			const temps = join(root, "quest-temp");
			mkdirSync(dir, { recursive: true });
			mkdirSync(join(temps, ID, "build"), { recursive: true });
			mkdirSync(join(temps, "QEST-20261001-OTHERS"));

			const said = await sealed(
				ID,
				undefined,
				sizes({ [dir]: 2e9, [join(temps, ID)]: 1.5e9 }),
				join(root, "workspaces"),
				nobody,
				temps,
			);

			expect(existsSync(dir), `${dir} is removed`).toBe(false);
			expect(existsSync(join(temps, ID)), "its temporary folder too").toBe(
				false,
			);
			expect(
				existsSync(join(temps, "QEST-20261001-OTHERS")),
				"another quest's stays",
			).toBe(true);
			expect(said).toBe("Removed its scratch folder, which held 3.5 GB.");
		});

		it("leaves both while a process works in the temporary folder", async () => {
			const dir = join(root, "workspaces", ID);
			const temps = join(root, "quest-temp");
			mkdirSync(dir, { recursive: true });
			mkdirSync(join(temps, ID), { recursive: true });

			const said = await sealed(
				ID,
				undefined,
				holds(1e9),
				join(root, "workspaces"),
				(folder) => (folder === join(temps, ID) ? [7] : []),
				temps,
			);

			expect(existsSync(dir), `${dir} is kept`).toBe(true);
			expect(existsSync(join(temps, ID)), "its temporary folder too").toBe(
				true,
			);
			expect(said).toContain("still works in it");
		});
	});

	describe("where a carry from this machine is owed a settle", () => {
		const SESSION = "01a19111-left";
		const owes = () => [{ session: SESSION, trees: 2 }];

		it("leaves the scratch folder standing, and says the settle that lets the trees go", async () => {
			const dir = join(root, ID);
			mkdirSync(join(dir, "handover"), { recursive: true });

			const said = await scratchRemoved(
				ID,
				undefined,
				holds(2.5e9),
				root,
				nobody,
				undefined,
				owes,
			);

			expect(existsSync(join(dir, "handover")), `${dir} is kept`).toBe(true);
			expect(said).toBe(
				`Left its scratch folder, which held 2.5 GB: this machine still holds 2 trees that session ${SESSION} left as a carry took it to another machine, and the record a settle lets them go by lies in that folder. \`pi-carry settle ${ID} --session ${SESSION}\` lets them go once that session runs where it was carried to.`,
			);
		});

		it("leaves its temporary folder with it", async () => {
			const dir = join(root, "workspaces", ID);
			const temps = join(root, "quest-temp");
			mkdirSync(dir, { recursive: true });
			mkdirSync(join(temps, ID), { recursive: true });

			await scratchRemoved(
				ID,
				undefined,
				holds(1),
				join(root, "workspaces"),
				nobody,
				temps,
				owes,
			);

			expect(existsSync(dir), `${dir} is kept`).toBe(true);
			expect(existsSync(join(temps, ID)), "its temporary folder too").toBe(
				true,
			);
		});

		it("reads the carries from the done files in the scratch it would remove", async () => {
			const home = join(root, "home");
			mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
			const from = handoverOf(root, ID, "kestrel");
			mkdirSync(from, { recursive: true });
			const done: Handover = {
				session: SESSION,
				quest: ID,
				cwd: "~/trees/app-topic",
				trees: [
					{
						path: "~/trees/app-topic",
						origin: "https://example.test/app.git",
						branch: "topic",
						head: "a".repeat(40),
						needs: [],
					},
				],
				at: "2026-12-18T07:00:00.000Z",
			};
			writeHandover(from, done);
			const read = (workspaces: string, hypha: string) =>
				leftUnsettled({
					workspaces,
					hypha,
					home,
					state: join(root, "state"),
					names: {
						record: "kestrel",
						hostname: "kestrel",
						recordAt: join(root, "record"),
						keptAt: join(root, "kept"),
					},
					runs: () => false,
				});

			const said = await scratchRemoved(
				ID,
				undefined,
				holds(1),
				root,
				nobody,
				undefined,
				read,
			);

			expect(existsSync(from), `${from} is kept`).toBe(true);
			expect(said).toContain(`pi-carry settle ${ID} --session ${SESSION}`);
		});

		it("removes the scratch folder once none is owed", async () => {
			const dir = join(root, ID);
			mkdirSync(join(dir, "handover", "kestrel"), { recursive: true });

			const said = await scratchRemoved(
				ID,
				undefined,
				holds(1e9),
				root,
				nobody,
				undefined,
				() => [],
			);

			expect(existsSync(dir), `${dir} is removed`).toBe(false);
			expect(said).toBe("Removed its scratch folder, which held 1.0 GB.");
		});
	});

	it("says nothing when the quest has no scratch folder", async () => {
		expect(
			await scratchRemoved(ID, undefined, async () => undefined, root, nobody),
		).toBe(undefined);
		expect(
			await scratchRemoved(
				null,
				undefined,
				async () => undefined,
				root,
				nobody,
			),
		).toBe(undefined);
	});
});

function ranOn(hostId: string, terminalHost?: string): QuestSession {
	return {
		id: `session-on-${hostId}`,
		process: { hostId, pid: 1, startToken: "t" },
		...(terminalHost
			? { terminal: { driverId: "kitty", value: "1", hostId: terminalHost } }
			: {}),
	};
}

function shareRecord(files: Record<string, readonly string[]>): void {
	const shared = join(root, "state", "mycelium", "shared");
	mkdirSync(shared, { recursive: true });
	const entries = Object.fromEntries(
		Object.entries(files).map(([path, machines]) => [
			path,
			{
				hash: "h",
				version: Object.fromEntries(machines.map((m) => [m, 1])),
			},
		]),
	);
	writeFileSync(join(shared, `${ID}.json`), JSON.stringify({ files: entries }));
}

describe("scratchLeftElsewhere", () => {
	const env = () => ({ XDG_STATE_HOME: join(root, "state") });

	it("names each other machine the quest's sessions ran on", () => {
		const said = scratchLeftElsewhere(
			ID,
			[ranOn("osprey"), ranOn("kestrel"), ranOn("skiff", "skiff")],
			"osprey",
			env(),
		);

		expect(said).toContain("may remain on kestrel and skiff");
		expect(said).not.toContain("osprey");
		expect(said).toContain("this machine removes only its own");
	});

	it("names a machine a share copied the quest's scratch to", () => {
		shareRecord({
			"record/README.md": ["osprey", "kestrel", "tern"],
			"notes/lab.md": ["osprey", "kestrel"],
		});

		const said = scratchLeftElsewhere(ID, [], "osprey", env());

		expect(said, "a copy of the record alone is no scratch").toContain(
			"may remain on kestrel, where",
		);
	});

	it("says nothing when only this machine held its scratch", () => {
		shareRecord({ "record/README.md": ["osprey", "kestrel"] });

		expect(scratchLeftElsewhere(ID, [ranOn("osprey")], "osprey", env())).toBe(
			undefined,
		);
	});
});
