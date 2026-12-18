/**
 * A let-go on a machine whose hostname isn't the name its node goes
 * by: the done file its carry wrote lies under the node's name, so
 * that is where the let-go reads it, and where no name it reads is
 * known to be the node's it lets nothing go and says the names.
 */

import { readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivedDir,
	noteArrived,
} from "../../../../lib/internal/carry/arrived-by.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { leftBy, leftDir } from "../../../../lib/internal/carry/left-by.ts";
import type { SettleLine } from "../../../../lib/internal/carry/settle.ts";
import { settledHere } from "../../../../lib/internal/carry/settle-here.ts";
import { exec, folder, lies, removeAll } from "./support/machines.ts";
import {
	carriedAway,
	roomTree,
	SESSION,
	worktreeIn,
} from "./support/settling.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
	for (const dir of [leftDir(), arrivedDir()]) {
		rmSync(dir, { recursive: true, force: true });
	}
});

const HYPHA = "QEST-20261116-A";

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

// A session that lands at rest has no pi here until it is woken, so
// nothing but the arrival's own record says it is back.
describe("a let-go of a carry whose session has arrived back since", () => {
	const BACK = { carry: "2026-12-18T09:00:00.000Z", took: [] };

	it("lets nothing go though no pi here runs the session, and says the session is back", async () => {
		const { asked, tree, lines } = await carriedUnder("kestrel");
		noteArrived(SESSION, BACK);

		const code = await settledHere({
			...asked,
			names: { ...READ, kept: "kestrel" },
		});

		expect(lines).toEqual([
			{
				kind: "failed",
				why: `This machine has had session ${SESSION} arrive back since the carry asked of left it, so what that carry left here is the session's again and nothing is let go; ask again once the session has next left this machine.`,
			},
		]);
		expect(code).toBe(1);
		expect(lies(tree), "the tree the session is back in").toBe("there");
	});

	it("settles where the arrival written down is from before that carry", async () => {
		noteArrived(SESSION, BACK);
		const before = new Date(Date.now() - 60_000);
		utimesSync(join(arrivedDir(), `${SESSION}.json`), before, before);
		const { asked, tree, lines } = await carriedUnder("kestrel");

		await settledHere({ ...asked, names: { ...READ, kept: "kestrel" } });

		expect(lines.at(-1)).toEqual({ kind: "settled", session: SESSION, let: 1 });
		expect(lies(tree)).toBe("gone");
	});

	// A done file's time is a fenced command's to write: set late, it
	// would have read the arrival as from before the carry.
	it("goes by this machine's own word of the carry, whatever time its done file says", async () => {
		const { asked, tree } = await carriedUnder("kestrel");
		noteArrived(SESSION, BACK);
		const file = doneFileOf(
			join(asked.workspaces, HYPHA, "handover", "kestrel"),
			SESSION,
		);
		const done = JSON.parse(readFileSync(file, "utf8"));
		const late = new Date(Date.now() + 3_600_000).toISOString();
		writeFileSync(file, JSON.stringify({ ...done, at: late }));

		const code = await settledHere({
			...asked,
			names: { ...READ, kept: "kestrel" },
		});

		expect(code).toBe(1);
		expect(lies(tree)).toBe("there");
	});
});

// A carry of the session asks of the trees it gave back, and its
// running here then keeps nothing (given-back.ts): what still keeps
// a checkout of its own is one line of the settle, pinned here.
describe("a settle a carry of the session asks, of a tree it gave back", () => {
	/** What is asked of the carry just made from `at`, and what it says. */
	const askedOf = (at: { home: string; from: string }) => {
		const lines: SettleLine[] = [];
		const asked = {
			exec,
			home: at.home,
			workspaces: join(at.from, "..", "..", ".."),
			hypha: HYPHA,
			session: SESSION,
			say: (line: SettleLine) => lines.push(line),
			self: process.pid,
			names: { ...READ, kept: "kestrel" },
		};
		const noted = leftBy(SESSION);
		if (noted === undefined) throw new Error("the carry wrote nothing down");
		return { asked, lines, givenBack: { noted, standing: {} } };
	};

	it("keeps a room's tree cut for its hypha, which a settle its node asks lets go", async () => {
		const at = await roomTree(made, HYPHA);
		await carriedAway(at, HYPHA, [at.tree]);
		const { asked, lines, givenBack } = askedOf(at);
		const room = { trees: at.trees };

		await settledHere({ ...asked, room, givenBack });

		expect(lines[0]).toEqual({
			kind: "tree",
			path: at.tree,
			did: "stays",
			why: "Its session runs on this machine as it is carried on, so a checkout of its own stays for the carry to take.",
		});
		expect(lines.at(-1), "nothing was let go").toMatchObject({ let: 0 });
		expect(lies(at.top), "the hypha's tree").toBe("there");

		const plain = await settledHere({ ...asked, room });

		expect(plain, "asked by its node, with no session seated").toBe(0);
		expect(lies(at.top), "the hypha's tree, then").toBe("gone");
	});

	it("keeps a plain checkout of the session's own", async () => {
		const home = folder(made, "home");
		const tree = await worktreeIn(made, home);
		const checkout = join(home, "src", "app");
		const from = join(folder(made, "scratch"), HYPHA, "handover", "kestrel");
		await carriedAway({ home, from }, HYPHA, [checkout, tree]);
		const { asked, lines, givenBack } = askedOf({ home, from });

		await settledHere({ ...asked, tree: "~/src/app", givenBack });

		expect(lines[0]).toMatchObject({ path: "~/src/app", did: "stays" });
		expect(lies(checkout), "the checkout").toBe("there");
		expect(lies(tree), "the worktree beside it").toBe("there");
	});
});
