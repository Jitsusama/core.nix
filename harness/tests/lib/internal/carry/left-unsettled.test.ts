/**
 * The carries from this machine that a hypha's end would leave with
 * no way to be settled (lib/internal/carry/left-unsettled.ts): which
 * a sealing keeps the scratch for, and what it says of them.
 */

import {
	chmodSync,
	mkdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { arrivalRecordOf } from "../../../../lib/internal/carry/arrival-record.ts";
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
	type LeftRead,
	leftUnsettled,
	type Unsettled,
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

/** What a handover says where every done file was read: `owed`, and none unread. */
const read = (...owed: Unsettled[]): LeftRead => ({ owed, unread: 0 });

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
		away: () => true,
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
		quest = HYPHA,
	}: {
		session?: string;
		under?: string;
		at?: string | null;
		quest?: string;
	} = {},
): { dir: string; done: Handover } {
	const dir = handoverOf(workspaces, HYPHA, under);
	mkdirSync(dir, { recursive: true });
	const done: Handover = {
		session,
		quest,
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

		expect(leftUnsettled(asked)).toEqual(read({ session: SESSION, trees: 1 }));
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

		expect(leftUnsettled(asked)).toEqual(
			read({ session: SESSION, trees: 2 }, { session: OTHER, trees: 1 }),
		);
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

		expect(leftUnsettled(asked)).toEqual(read());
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

		expect(leftUnsettled(asked)).toEqual(read({ session: SESSION, trees: 1 }));
	});

	it("takes no settle kept of another carry of the session", () => {
		const { workspaces, home, state, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);
		keepLeft(state, HYPHA, SESSION, {
			carry: "2026-12-17T07:00:00.000Z",
			settled: [{ kind: "settled", session: SESSION, let: 1 }],
		});

		expect(leftUnsettled(asked)).toEqual(read({ session: SESSION, trees: 1 }));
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

		expect(leftUnsettled(asked)).toEqual(read({ session: SESSION, trees: 1 }));
	});

	it("counts a tree that stands through a link, as a settle reads it", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "elsewhere"), { recursive: true });
		symlinkSync(
			join(home, "trees", "elsewhere"),
			join(home, "trees", "app-topic"),
		);
		carried(workspaces, ["~/trees/app-topic"]);

		expect(leftUnsettled(asked)).toEqual(read({ session: SESSION, trees: 1 }));
	});

	it("names none where no tree the carry left stands", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees"), { recursive: true });
		writeFileSync(join(home, "trees", "file"), "");
		symlinkSync(
			join(home, "trees", "nowhere"),
			join(home, "trees", "dangling"),
		);
		carried(workspaces, [
			"~/trees/gone",
			"~/trees/file",
			"~/trees/dangling",
			// Each of these throws where a missing path doesn't: one past a
			// file, one too long to be a name, and one holding a NUL.
			"~/trees/file/within",
			`~/trees/${"a".repeat(5000)}`,
			"~/trees/nul\u0000",
		]);

		expect(leftUnsettled(asked)).toEqual(read());
	});

	it("names none where the session is away on no carry from here", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		mkdirSync(join(home, "trees", "other"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);
		carried(workspaces, ["~/trees/other"], { session: OTHER });
		const askedOf: string[] = [];

		const left = leftUnsettled({
			...asked,
			away: (session, here) => {
				askedOf.push(`${session} from ${here}`);
				return session === OTHER;
			},
		});

		expect(left).toEqual(read({ session: OTHER, trees: 1 }));
		expect(askedOf, "asked under the name its done file lies under").toEqual([
			`${SESSION} from kestrel`,
			`${OTHER} from kestrel`,
		]);
	});

	it("reads by itself whether the session came back: owed until an arrival here is recorded", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"]);
		const { away: _, ...byItself } = asked;

		expect(leftUnsettled(byItself), "away").toEqual(
			read({ session: SESSION, trees: 1 }),
		);

		const record = arrivalRecordOf(join(workspaces, HYPHA), SESSION);
		mkdirSync(join(record, ".."), { recursive: true });
		writeFileSync(record, JSON.stringify({ session: SESSION, whole: true }));

		expect(leftUnsettled(byItself), "come back").toEqual(read());
	});

	it("names none for the done file a carry writes under the hypha's own id", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { session: HYPHA });

		expect(leftUnsettled(asked)).toEqual(read());
	});

	it("names none for a done file that names another hypha", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], {
			quest: "QEST-20261218-ANOTHR",
		});

		expect(leftUnsettled(asked)).toEqual(read());
	});

	it("names none for a done file with no stamp, whose settles nothing keeps", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { at: null });

		expect(leftUnsettled(asked)).toEqual(read());
	});

	it("names none for a done file another machine wrote", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { under: "osprey" });

		expect(leftUnsettled(asked)).toEqual(read());
	});

	it("reads the folder under its hostname too where its node recorded no name", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { under: "kestrel-host" });
		const { record: _, ...unrecorded } = NAMES;

		const owed = leftUnsettled({ ...asked, names: unrecorded });

		expect(owed).toEqual(read({ session: SESSION, trees: 1 }));
	});

	it("reads the folder under the name the machine keeps for its node, once a session", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		mkdirSync(join(home, "trees", "other"), { recursive: true });
		carried(workspaces, ["~/trees/app-topic"], { under: "skiff" });
		carried(workspaces, ["~/trees/app-topic", "~/trees/other"], {
			under: "kestrel-host",
		});
		const { record: _, ...unrecorded } = NAMES;

		const owed = leftUnsettled({
			...asked,
			names: { ...unrecorded, kept: "skiff" },
		});

		expect(owed).toEqual(read({ session: SESSION, trees: 1 }));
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

		expect(leftUnsettled(asked)).toEqual(read());
	});

	it("names none where the hypha has no handover, or a file lies where its folder would", () => {
		const { workspaces, asked } = machine();
		expect(leftUnsettled(asked), "no scratch at all").toEqual(read());

		mkdirSync(join(workspaces, HYPHA, "handover"), { recursive: true });
		writeFileSync(handoverOf(workspaces, HYPHA, "kestrel"), "no folder");

		expect(leftUnsettled(asked), "a file at its folder").toEqual(read());
	});

	it("reads no done file through a link, at the machine's folder or the handover's", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		// Another hypha's handover, as a fenced command could point at it.
		const theirs = join(workspaces, "QEST-20261218-ANOTHR", "handover");
		mkdirSync(join(theirs, "kestrel"), { recursive: true });
		writeFileSync(
			doneFileOf(join(theirs, "kestrel"), SESSION),
			JSON.stringify({
				session: SESSION,
				quest: HYPHA,
				cwd: "~",
				trees: [tree("~/trees/app-topic")],
				at: CARRY,
			}),
		);
		const handover = join(workspaces, HYPHA, "handover");
		mkdirSync(handover, { recursive: true });
		symlinkSync(join(theirs, "kestrel"), join(handover, "kestrel"));

		expect(leftUnsettled(asked), "the machine's folder a link").toEqual(read());

		rmSync(handover, { recursive: true });
		symlinkSync(theirs, handover);

		expect(leftUnsettled(asked), "the handover a link").toEqual(read());
	});

	it("counts as unread a done file larger than one grows, read no further", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		const { dir, done } = carried(workspaces, ["~/trees/app-topic"]);
		writeFileSync(
			doneFileOf(dir, SESSION),
			JSON.stringify({ ...done, title: "t".repeat(1024 * 1024) }),
		);

		expect(leftUnsettled(asked)).toEqual({ owed: [], unread: 1 });
	});

	it("reads the first sixty-four done files of a folder and counts the rest unread", () => {
		const { workspaces, home, asked } = machine();
		mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
		for (let n = 0; n < 66; n += 1) {
			carried(workspaces, n === 65 ? ["~/trees/app-topic"] : [], {
				session: `01a19${String(n).padStart(3, "0")}-left`,
			});
		}

		expect(leftUnsettled(asked)).toEqual({ owed: [], unread: 2 });
	});

	it.skipIf(process.getuid?.() === 0)(
		"counts as unread a done file or a folder that is there and won't open",
		() => {
			const { workspaces, home, asked } = machine();
			mkdirSync(join(home, "trees", "app-topic"), { recursive: true });
			const { dir } = carried(workspaces, ["~/trees/app-topic"]);
			carried(workspaces, ["~/trees/app-topic"], { session: OTHER });
			chmodSync(doneFileOf(dir, SESSION), 0o000);

			expect(leftUnsettled(asked), "one file closed").toEqual({
				owed: [{ session: OTHER, trees: 1 }],
				unread: 1,
			});

			chmodSync(dir, 0o000);
			try {
				expect(leftUnsettled(asked), "its folder closed").toEqual({
					owed: [],
					unread: 1,
				});
			} finally {
				chmodSync(dir, 0o700);
			}
		},
	);
});

describe("what a sealing says of the carries it keeps the scratch for", () => {
	it("says whose trees this machine holds, who asks their settle, and the session's way to ask sooner", () => {
		expect(unsettledSaid(read({ session: SESSION, trees: 2 }))).toBe(
			`Session ${SESSION} was carried from this machine and 2 trees it left still stand here, which a settle judges by the record in that folder. This machine's node asks that settle once the session has run a day where it went; the session asks it sooner with \`hypha tree-release\` and \`machine\` naming this machine.`,
		);
	});

	it("names two sessions, and of more the first three with a count of the rest", () => {
		const owed = [
			{ session: OTHER, trees: 1 },
			{ session: SESSION, trees: 2 },
			{ session: "01a19333-left", trees: 1 },
			{ session: "01a19444-left", trees: 1 },
		];
		const end =
			"which a settle judges by the records in that folder. This machine's node asks each settle once its session has run a day where it went; a session asks its own sooner with `hypha tree-release` and `machine` naming this machine.";

		expect(unsettledSaid(read(...owed.slice(0, 2)))).toBe(
			`Sessions ${OTHER} and ${SESSION} were carried from this machine and 3 trees they left still stand here, ${end}`,
		);
		expect(unsettledSaid(read(...owed))).toBe(
			`Sessions ${OTHER}, ${SESSION}, 01a19333-left and 1 more were carried from this machine and 5 trees they left still stand here, ${end}`,
		);
	});

	it("says one tree as one", () => {
		expect(unsettledSaid(read({ session: SESSION, trees: 1 }))).toContain(
			"and 1 tree it left still stands here,",
		);
	});

	it("says the records it couldn't read, and who takes the folder", () => {
		const unread =
			"That folder holds 2 records of a carry from this machine that can't be read, so whether a tree such a carry left still stands here isn't known; this machine's node and its disk guard take the folder as they take any ended hypha's.";

		expect(unsettledSaid({ owed: [], unread: 2 })).toBe(unread);
		expect(
			unsettledSaid({ owed: [{ session: SESSION, trees: 1 }], unread: 2 }),
		).toMatch(/naming this machine\. That folder holds 2 records /);
	});

	it("says nothing where no carry is owed a settle and each was read", () => {
		expect(unsettledSaid(read())).toBeUndefined();
	});
});
