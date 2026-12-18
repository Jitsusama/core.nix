/**
 * What `pi-carry shed` takes of an ended hypha's temporary folder
 * where a machine keeps that apart from the scratch: before the
 * scratch and by the scratch's terms, on a line of its own, while the
 * ask answers for the scratch alone.
 */

import * as disk from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type EndedLine,
	shedEndedTemp,
} from "../../../../lib/internal/carry/shed-ended.ts";
import { removeNamedIn } from "../../../../lib/internal/files/remove-tree.ts";
import {
	endedScratch,
	HYPHA,
	machine,
	machineThatListed,
	made,
	recordedIn,
	recordSays,
	shed,
	tempApart,
} from "./support/ended.ts";
import { removeAll } from "./support/machines.ts";

afterEach(() => removeAll(made));

describe("an ended hypha's temporary folder that lies apart from its scratch", () => {
	it("is listed before the scratch by a machine's first ask, which takes neither", async () => {
		const at = machine();
		endedScratch(at);
		const { temps, temp } = tempApart(at);

		const { lines, why } = await shed(at, { temps });

		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "listed", bytes: 4 },
			{ kind: "scratch", path: at.scratch, did: "listed", bytes: 11 },
		]);
		expect(why).toMatch(/^No ask on this machine had named/);
		expect(disk.existsSync(join(temp, "lab", "core")), "it stands").toBe(true);
		expect(disk.existsSync(join(at.scratch, "notes")), "so does it").toBe(true);
	});

	it.skipIf(process.getuid?.() === 0)(
		"goes whole though a killed test left a folder in it closed to its own account",
		async () => {
			const at = machineThatListed();
			endedScratch(at);
			const { temps, temp } = tempApart(at);
			const closed = join(temp, "lab");
			disk.chmodSync(closed, 0o000);

			const { lines, why } = await shed(at, { temps }).finally(() => {
				// Left closed where it stayed, no tidy could take it.
				if (disk.existsSync(closed)) disk.chmodSync(closed, 0o700);
			});

			expect(why).toBeUndefined();
			expect(lines[0]).toEqual({
				kind: "temp",
				path: temp,
				did: "let go",
				bytes: 4,
			});
			expect(disk.readdirSync(temps), "nothing of it is left").toEqual([]);
		},
	);

	it("goes whole with the scratch at an ask after, each written down as going first", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const { temps, temp } = tempApart(at);
		disk.writeFileSync(join(temp, ".old.before-share-1"), "no copy aside");

		const { lines, why } = await shed(at, { temps });

		expect(why).toBeUndefined();
		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "let go", bytes: 17 },
			{
				kind: "scratch",
				path: at.scratch,
				did: "let go",
				bytes: 11,
				aside: [],
			},
		]);
		expect(disk.readdirSync(temps), "nothing of it is left").toEqual([]);
		expect(
			recordedIn(at.state).map((line) => {
				const { path, did } = line as EndedLine;
				return `${did} ${path}`;
			}),
		).toEqual([
			`going ${temp}`,
			`let go ${temp}`,
			`going ${at.scratch}`,
			`let go ${at.scratch}`,
		]);
	});

	it("goes though the scratch is gone already, which is all the ask answers for", async () => {
		const at = machineThatListed();
		recordSays(at, "retired");
		const { temps, temp } = tempApart(at);

		const { lines, why } = await shed(at, { temps });

		expect(why).toBeUndefined();
		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "let go", bytes: 4 },
			{ kind: "scratch", path: at.scratch, did: "gone" },
		]);
	});

	it("stays with why on its own line, and the ask answers for the scratch alone", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const { temps, temp } = tempApart(at);

		const { lines, why } = await shed(at, {
			temps,
			remove: (held, name) => {
				if (name === "lab") throw new Error("lab: Permission denied");
				removeNamedIn(held, name);
			},
		});

		expect(why, "the scratch went").toBeUndefined();
		expect(lines.map((line) => `${line.kind} ${line.did}`)).toEqual([
			"temp kept",
			"scratch let go",
		]);
		expect(lines[0]?.why).toBe(
			"What is left of it wouldn't go: lab: Permission denied.",
		);
		expect(disk.existsSync(join(temp, "lab", "core")), "it stands").toBe(true);
	});

	it("stays with the scratch while a process works in either, as at the hypha's own end", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const { temps, temp } = tempApart(at);
		const busy = "Process 4321 works in it or has a file open in it.";

		const inScratch = await shed(at, {
			temps,
			working: (folder) => (folder === at.scratch ? [4321] : []),
		});
		const inTemp = await shed(at, {
			temps,
			working: (folder) => (folder === temp ? [4321] : []),
		});

		expect(inScratch.lines).toEqual([
			{
				kind: "temp",
				path: temp,
				did: "stays",
				why: "Its hypha's scratch is in use, so it stays with it.",
			},
			{ kind: "scratch", path: at.scratch, did: "stays", why: busy },
		]);
		expect(inTemp.lines).toEqual([
			{ kind: "temp", path: temp, did: "stays", why: busy },
			{
				kind: "scratch",
				path: at.scratch,
				did: "stays",
				why: "Its hypha's temporary folder is in use, so it stays with it.",
			},
		]);
		expect(disk.existsSync(join(temp, "lab", "core")), "it stands").toBe(true);
	});

	it("is said nothing of, and stands, where its name or the folder of them is a link", async () => {
		const at = machineThatListed();
		recordSays(at, "concluded");
		const { temps, temp } = tempApart(at);
		const elsewhere = join(at.home, "elsewhere");
		disk.renameSync(temp, elsewhere);
		disk.symlinkSync(elsewhere, temp);
		const linked = join(at.home, "linked");
		disk.symlinkSync(temps, linked);

		const byName = await shed(at, { temps });
		disk.unlinkSync(temp);
		disk.renameSync(elsewhere, temp);
		const byRoot = await shed(at, { temps: linked });

		expect(byName.lines.map((line) => line.kind)).toEqual(["scratch"]);
		expect(byRoot.lines.map((line) => line.kind)).toEqual(["scratch"]);
		expect(disk.existsSync(join(temp, "lab", "core")), "it stands").toBe(true);
	});

	it("is said nothing of where none lies there, or no folder of them does", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const temps = join(at.home, "temps");

		const none = await shed(at, { temps });
		endedScratch(at);
		disk.mkdirSync(temps);
		const empty = await shed(at, { temps });

		expect(none.lines.map((line) => line.kind)).toEqual(["scratch"]);
		expect(empty.lines.map((line) => line.kind)).toEqual(["scratch"]);
	});

	it("goes alone at the machine's own sweep, which leaves the scratch and says no line of it", async () => {
		const at = machineThatListed();
		endedScratch(at);
		const { temps, temp } = tempApart(at);
		const lines: EndedLine[] = [];

		const why = await shedEndedTemp(
			{
				hypha: HYPHA,
				root: at.root,
				temps,
				records: at.records,
				state: at.state,
				seated: () => undefined,
				working: () => [],
				say: (line) => lines.push(line),
			},
			true,
		);

		expect(why).toBeUndefined();
		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "let go", bytes: 4 },
		]);
		expect(disk.existsSync(temp), "it is gone").toBe(false);
		expect(disk.existsSync(join(at.scratch, "notes")), "it stands").toBe(true);
	});

	it("is listed by the sweep's first pass on a machine, which takes none and spends no ask's first listing", async () => {
		const at = machine();
		endedScratch(at);
		const { temps, temp } = tempApart(at);
		const lines: EndedLine[] = [];

		const why = await shedEndedTemp(
			{
				hypha: HYPHA,
				root: at.root,
				temps,
				records: at.records,
				state: at.state,
				seated: () => undefined,
				working: () => [],
				say: (line) => lines.push(line),
			},
			false,
		);

		expect(why).toMatch(/^No ask on this machine had named/);
		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "listed", bytes: 4 },
		]);
		expect(disk.existsSync(join(temp, "lab", "core")), "it stands").toBe(true);
		expect(
			disk.existsSync(join(at.state, ".listed")),
			"an ask's first listing is still to come",
		).toBe(false);
	});

	it("stays where the hypha's record doesn't say it ended, as its scratch does", async () => {
		const at = machineThatListed();
		endedScratch(at);
		recordSays(at, "active");
		const { temps, temp } = tempApart(at);

		const { lines } = await shed(at, { temps });

		const why = "Its hypha's record here doesn't say it has ended.";
		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "stays", why },
			{ kind: "scratch", path: at.scratch, did: "stays", why },
		]);
	});
});
