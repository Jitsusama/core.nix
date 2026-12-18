/**
 * A let-go on a machine whose hostname isn't the name its node goes
 * by: the done file its carry wrote lies under the node's name, so
 * that is where the let-go reads it, and where no name it reads is
 * known to be the node's it lets nothing go and says the names.
 */

import { readdirSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { SettleLine } from "../../../../lib/internal/carry/settle.ts";
import {
	arrivalUnderWay,
	arrivesApart,
} from "../../../../lib/internal/carry/settle-arrive-apart.ts";
import { settledHere } from "../../../../lib/internal/carry/settle-here.ts";
import { exec, folder, lies, removeAll } from "./support/machines.ts";
import { carriedAway, SESSION, worktreeIn } from "./support/settling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const HYPHA = "QEST-20261116-A";
/** Long enough ago that no mark of then stands. */
const LONG_AGO = new Date(Date.now() - 600_000);

/** Where a machine of these tests reads its names, and its hostname. */
const READ = {
	hostname: "nixos",
	recordAt: "/state/mycelium/machine",
	keptAt: "/kept/name",
};

/** A carry of one tree, its done file under the handover folder named `under`. */
async function carriedUnder(under: string) {
	const home = folder(made, "home");
	const workspaces = folder(made, "scratch");
	const tree = await worktreeIn(made, home);
	const from = join(workspaces, HYPHA, "handover", under);
	await carriedAway({ home, from }, HYPHA, [tree]);
	const lines: SettleLine[] = [];
	const asked = {
		exec,
		home,
		workspaces,
		hypha: HYPHA,
		session: SESSION,
		say: (line: SettleLine) => lines.push(line),
		self: process.pid,
	};
	return { asked, tree, lines };
}

describe("a let-go asked while an arrival of the same session is under way here", () => {
	it("lets no tree go and says why, then settles once that arrival's mark stands no more", async () => {
		const { asked, tree, lines } = await carriedUnder("kestrel");
		const dir = join(folder(made, "state"), "apart");
		const here = { ...asked, names: { ...READ, kept: "kestrel" }, apart: dir };
		const arrival = await arrivesApart({ dir, hypha: HYPHA, session: SESSION });

		const during = await settledHere(here);
		const stood = lies(tree);
		const said = lines.splice(0);
		if ("ends" in arrival) arrival.ends();
		for (const name of readdirSync(dir)) {
			utimesSync(join(dir, name), LONG_AGO, LONG_AGO);
		}
		const after = await settledHere(here);

		expect(during, "its code while the arrival was under way").toBe(1);
		expect(said).toEqual([{ kind: "failed", why: arrivalUnderWay(SESSION) }]);
		expect(stood, "the tree while the arrival was under way").toBe("there");
		expect(after, "its code once the arrival's mark stood no more").toBe(0);
		expect(lines.at(-1)).toEqual({ kind: "settled", session: SESSION, let: 1 });
		expect(lies(tree), "the tree once it settled").toBe("gone");
	});
});

describe("a let-go where the hostname isn't the node's name", () => {
	it("settles by the done file under the name the machine keeps for its node", async () => {
		const { asked, tree, lines } = await carriedUnder("kestrel");

		const code = await settledHere({
			...asked,
			names: { ...READ, kept: "kestrel" },
		});

		expect(lines.at(-1)).toEqual({ kind: "settled", session: SESSION, let: 1 });
		expect(code).toBe(0);
		expect(lies(tree), "the tree the carry left is let go").toBe("gone");
	});

	it("settles by the done file under its hostname where the carry wrote it there", async () => {
		const { asked, lines } = await carriedUnder("nixos");

		const code = await settledHere({
			...asked,
			names: { ...READ, kept: "kestrel" },
		});

		expect(lines.at(-1)).toEqual({ kind: "settled", session: SESSION, let: 1 });
		expect(code).toBe(0);
	});

	it("reads only the record's name where the node recorded one here", async () => {
		const { asked, tree, lines } = await carriedUnder("nixos");

		const code = await settledHere({
			...asked,
			names: { ...READ, record: "kestrel", kept: "kestrel" },
		});

		expect(code).toBe(1);
		expect(lines).toEqual([
			{
				kind: "failed",
				why: `No done file in ${join(asked.workspaces, HYPHA, "handover", "kestrel")} names session ${SESSION}, so nothing here was carried to let go.`,
			},
		]);
		expect(lies(tree)).toBe("there");
	});

	it("lets nothing go on a hostname alone where the done file lies under another name, and says the names it read", async () => {
		const { asked, tree, lines } = await carriedUnder("kestrel");

		const code = await settledHere({
			...asked,
			names: READ,
		});

		expect(code).toBe(1);
		expect(lines).toEqual([
			{
				kind: "failed",
				why: `This machine reads its name as nixos, from its hostname alone: no record of the name its node goes by is at /state/mycelium/machine or /kept/name. No done file under that name names session ${SESSION}, and one under kestrel does, which is this machine's only if its node goes by that name, so nothing is let go. Ask the let-go again; where it answers the same, tell whoever keeps this machine's node that its name is recorded nowhere this account reads.`,
			},
		]);
		expect(lies(tree), "a guessed name lets no tree go").toBe("there");
	});
});
