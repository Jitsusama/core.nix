/**
 * The carries from this machine that a hypha's end would leave with
 * no way to be settled (lib/internal/carry/left-unsettled.ts): which
 * a sealing keeps the scratch for, and what it says of them.
 */

import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	doneFileOf,
	type Handover,
	handoverOf,
	writeHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { keepLeft } from "../../../../lib/internal/carry/left-kept.ts";
import {
	leftRecordAt,
	recordOf,
} from "../../../../lib/internal/carry/left-record.ts";
import {
	leftUnsettled,
	unsettledSaid,
} from "../../../../lib/internal/carry/left-unsettled.ts";
import type { NamesHere } from "../../../../lib/internal/machine/machine.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const HYPHA = "QEST-20261218-SEALED";
const SESSION = "01a19111-left";
const OTHER = "01a19222-left";
const CARRY = "2026-12-18T07:00:00.000Z";
const HEAD = "a".repeat(40);

/** This machine, as its node recorded its name. */
const NAMES: NamesHere = {
	record: "kestrel",
	hostname: "kestrel-host",
	recordAt: "/nowhere/record",
	keptAt: "/nowhere/kept",
};

/** A tree a done file names at `path`, within home. */
const tree = (path: string) => ({
	path,
	origin: "https://example.test/app.git",
	branch: "topic",
	head: HEAD,
	needs: [],
});

/** The folders one case stands on, and what is asked of them. */
function machine() {
	const workspaces = folder(made, "workspaces");
	const home = folder(made, "home");
	const state = folder(made, "state");
	const asked = {
		workspaces,
		hypha: HYPHA,
		home,
		state,
		names: NAMES,
		runs: () => false,
	};
	return { workspaces, home, state, asked };
}

/** Writes `session`'s done file under `under`, naming `trees`, stamped unless `at` is null. */
function carried(
	workspaces: string,
	trees: readonly string[],
	{
		session = SESSION,
		under = "kestrel",
		at = CARRY as string | null,
	}: { session?: string; under?: string; at?: string | null } = {},
): { dir: string; done: Handover } {
	const dir = handoverOf(workspaces, HYPHA, under);
	mkdirSync(dir, { recursive: true });
	const done: Handover = {
		session,
		quest: HYPHA,
		cwd: "~/trees/app-topic",
		trees: trees.map(tree),
		...(at === null ? {} : { at }),
	};
	writeHandover(dir, done);
	return { dir, done };
}

describe("the carries a hypha's end would leave unsettled", () => {
	it("names a session whose carry left a tree that stands and no settle ended", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);

		expect(leftUnsettled(asked)).toEqual([{ session: SESSION, trees: 1 }]);
	});

	it("counts only the trees that stand, and each session once", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		mkdirSync(join(home, "trees", "lib-topic"), { recursive: true });
		mkdirSync(join(home, "trees", "other"), { recursive: true });
		carried(workspaces, [
			"~/trees/app-topic",
			"~/trees/lib-topic",
			"~/trees/gone",
		]);
		carried(workspaces, ["~/trees/other"], { session: OTHER });

		expect(leftUnsettled(asked)).toEqual([
			{ session: OTHER, trees: 1 },
			{ session: SESSION, trees: 2 },
		]);
	});

	it("names none once a settle of the whole carry ended, as this machine's state keeps it", () => {
		const { workspaces, home, state, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);
		keepLeft(state, HYPHA, SESSION, {
			carry: CARRY,
			settled: [
				{ kind: "tree", path: "~/trees/app-topic", did: "stays" },
				{ kind: "settled", session: SESSION, let: 0 },
			],
		});

		expect(leftUnsettled(asked)).toEqual([]);
	});

	it("still names one whose settle kept a tree and ended on a failure", () => {
		const { workspaces, home, state, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);
		keepLeft(state, HYPHA, SESSION, {
			carry: CARRY,
			settled: [
				{ kind: "tree", path: "~/trees/app-topic", did: "kept", why: "work" },
				{ kind: "failed", why: "1 of its trees holds work the carry lacks" },
			],
		});

		expect(leftUnsettled(asked)).toEqual([{ session: SESSION, trees: 1 }]);
	});

	it("takes no settle kept of another carry of the session", () => {
		const { workspaces, home, state, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);
		keepLeft(state, HYPHA, SESSION, {
			carry: "2026-12-17T07:00:00.000Z",
			settled: [{ kind: "settled", session: SESSION, let: 1 }],
		});

		expect(leftUnsettled(asked)).toEqual([{ session: SESSION, trees: 1 }]);
	});

	it("takes no record beside the done file for a settle that ended", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		const { dir, done } = carried(workspaces, ["~/trees/app-topic"]);
		// A fenced command of the hypha can write the scratch, this record too.
		const record = recordOf({
			done,
			settled: [{ kind: "settled", session: SESSION, let: 1 }],
			now: Date.parse(CARRY),
		});
		writeFileSync(leftRecordAt(dir, SESSION), JSON.stringify(record));

		expect(leftUnsettled(asked)).toEqual([{ session: SESSION, trees: 1 }]);
	});

	it("names none where no tree the carry left stands, a link there being none", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "elsewhere"), { recursive: true });
		symlinkSync(
			join(home, "trees", "elsewhere"),
			join(home, "trees", "app-topic"),
		);
		carried(workspaces, ["~/trees/app-topic", "~/trees/gone"]);

		expect(leftUnsettled(asked)).toEqual([]);
	});

	it("names none where the session runs on this machine again", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);

		const owed = leftUnsettled({ ...asked, runs: (id) => id === SESSION });

		expect(owed).toEqual([]);
	});

	it("names none for a done file with no stamp, whose settles nothing keeps", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { at: null });

		expect(leftUnsettled(asked)).toEqual([]);
	});

	it("names none for a done file another machine wrote", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { under: "osprey" });

		expect(leftUnsettled(asked)).toEqual([]);
	});

	it("reads the folder under its hostname too where its node recorded no name", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { under: "kestrel-host" });
		const { record: _, ...unrecorded } = NAMES;

		const owed = leftUnsettled({ ...asked, names: unrecorded });

		expect(owed).toEqual([{ session: SESSION, trees: 1 }]);
	});

	it("names none for a done file that names another session than its own name", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		const { dir } = carried(workspaces, ["~/trees/app-topic"]);
		writeFileSync(
			doneFileOf(dir, OTHER),
			JSON.stringify({
				session: SESSION,
				quest: HYPHA,
				cwd: "~",
				trees: [tree("~/trees/app-topic")],
				at: CARRY,
			}),
		);
		rmSync(doneFileOf(dir, SESSION));

		expect(leftUnsettled(asked)).toEqual([]);
	});

	it("names none where the hypha has no handover, or a file lies where its folder would", () => {
		const { workspaces, asked } = machine();
		expect(leftUnsettled(asked), "no scratch at all").toEqual([]);

		mkdirSync(join(workspaces, HYPHA, "handover"), { recursive: true });
		writeFileSync(handoverOf(workspaces, HYPHA, "kestrel"), "no folder");

		expect(leftUnsettled(asked), "a file at its folder").toEqual([]);
	});
});

describe("what a sealing says of the carries it keeps the scratch for", () => {
	it("says the machine's trees, whose they are, and the settle that lets them go", () => {
		expect(unsettledSaid(HYPHA, [{ session: SESSION, trees: 2 }])).toBe(
			`this machine still holds 2 trees that session ${SESSION} left as a carry took it to another machine, and the record a settle lets them go by lies in that folder. \`pi-carry settle ${HYPHA} --session ${SESSION}\` lets them go once that session runs where it was carried to.`,
		);
	});

	it("names the first of several sessions and counts the rest", () => {
		const said = unsettledSaid(HYPHA, [
			{ session: OTHER, trees: 1 },
			{ session: SESSION, trees: 2 },
			{ session: "01a19333-left", trees: 1 },
		]);

		expect(said).toBe(
			`this machine still holds 4 trees that session ${OTHER} and 2 more sessions left as carries took them to other machines, and the records a settle lets them go by lie in that folder. \`pi-carry settle ${HYPHA} --session ${OTHER}\` lets that session's go once it runs where it was carried to, and the same asked of each other session lets its own go.`,
		);
	});

	it("says nothing where no carry is owed a settle", () => {
		expect(unsettledSaid(HYPHA, [])).toBeUndefined();
	});
});
