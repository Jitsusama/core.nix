/**
 * What a pass reads of this machine for a folder no record speaks
 * for (`extensions/quest-workflow/sessions/lanes-swept.ts`): the
 * node by its reader, asked of the sessions a record names for the
 * folder or under it and of those by the folder's name that it
 * lists or this machine keeps a log of; a handover here, asked of
 * one the node says nothing of; the tree records; a folder read
 * once it is moved; and every reading that wasn't made thrown.
 */

import {
	mkdirSync,
	mkdtempSync,
	renameSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { unrecordedHere } from "../../../../extensions/quest-workflow/sessions/lanes-swept.ts";
import type { Named } from "../../../../lib/internal/room/lanes-named.ts";

const LISTED = "01a24551-25de-7528-af05-ab00eba482f1";
const RECORDED = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const FOLDER = "/room/trees/aaaaaa-1205082752-3b885b54";
const NAMED = "/room/trees/aaaaaa-1210011829-92a86aed";
const READER = "/run/current-system/sw/bin/mycelium";
/** A session no record names, whose id ends as FOLDER's name does. */
const ITS_OWN = "01a24551-25de-7528-af05-ab003b885b54";
const HYPHA = "QEST-20261107-CARRY4";
const LEFT = Date.parse("2026-11-01T07:00:00.000Z");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "lanes-swept-unrecorded-"));
	mkdirSync(join(root, "logs"));
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

const naming = (below: [string, string[]][] = []): Named => ({
	beganIn: new Map(),
	records: new Map(),
	hyphaeOf: new Map(),
	under: new Map(),
	below: new Map(below),
});

/** The reading of a machine whose node answers each call by `said`, and the calls it got. */
function here(
	said: (asked: string) => unknown,
	over: { named?: Named; treeRecords?: string } = {},
) {
	const workers = join(root, "workers");
	mkdirSync(workers, { recursive: true });
	writeFileSync(join(workers, "work-worker.sock"), "");
	const calls: string[][] = [];
	const reading = unrecordedHere({
		sight: {
			env: { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: root },
			frees: () => undefined,
			reader: () => READER,
			workers,
			exec: async (command, args) => {
				calls.push([command, ...args]);
				const stdout = JSON.stringify(said(args[0] ?? ""));
				return { code: 0, stdout, stderr: "" };
			},
		},
		trees: "/room/trees",
		place: "/room/trees/.pi-work/.lanes-aside",
		machine: "kestrel",
		named: () => over.named,
		record: () => undefined,
		treeRecords: over.treeRecords ?? join(root, "no-tree-records"),
		logs: join(root, "logs"),
		left: {
			workspaces: join(root, "workspaces"),
			here: "kestrel",
			now: () => LEFT + 45 * 24 * 60 * 60 * 1000,
		},
	});
	return { reading, calls };
}

/** A log this machine keeps of ITS_OWN, in a folder named for where it began. */
function logged() {
	const began = join(root, "logs", "--room-trees--");
	mkdirSync(began, { recursive: true });
	writeFileSync(join(began, `2026-12-03T18-55-57Z_${ITS_OWN}.jsonl`), "");
}

describe("what a pass reads of this machine for a folder no record speaks for", () => {
	it("asks the node whether it answers by the system's reader, and says why where it doesn't", async () => {
		const answers = here(() => ({
			"00000000-0000-7000-8000-000000000000": { is: "unknown" },
		}));
		const silent = here(() => ({}));

		expect(await answers.reading.nodeAnswers()).toBeUndefined();
		expect(answers.calls.map((call) => call.slice(0, 2))).toEqual([
			[READER, "stands"],
		]);
		expect(await silent.reading.nodeAnswers()).toContain(
			"stands by no word known here",
		);
	});

	it("asks the node of each session a record names with a folder under it and of each it knows by the folder's name, and lists the sessions it knows once a pass", async () => {
		const { reading, calls } = here(
			(asked) =>
				asked === "sessions"
					? {
							Ok: {
								Sessions: [
									{ id: ITS_OWN, state: "idle" },
									{ id: LISTED, state: "idle" },
								],
							},
						}
					: {
							[ITS_OWN]: { is: "parked" },
							[RECORDED]: { is: "ended", by: ["own", "seen", "leaving"] },
						},
			{ named: naming([[FOLDER, [RECORDED]]]) },
		);

		const speaks = await reading.nodeSpeaks(FOLDER, []);
		const beside = await reading.nodeSpeaks(NAMED, []);

		expect(speaks).toBe(
			`the node says session ${ITS_OWN}, whose id ends as its name does, is parked`,
		);
		expect(beside).toBeUndefined();
		expect(calls.map((call) => [call[1], ...call.slice(7)])).toEqual([
			["sessions"],
			["stands", ITS_OWN, RECORDED],
		]);
	});

	it("asks the node of a session a record names for the folder itself, and keeps the folder where the node lists that one as living and says it ended", async () => {
		const { reading, calls } = here(
			(asked) =>
				asked === "sessions"
					? { Ok: { Sessions: [{ id: LISTED, state: "unreachable" }] } }
					: { [LISTED]: { is: "ended", by: ["own", "seen", "leaving"] } },
			{ named: naming() },
		);

		expect(await reading.nodeSpeaks(FOLDER, [LISTED])).toBe(
			`the node lists session ${LISTED}, which a record names for it, as one that hasn't ended`,
		);
		expect(calls.at(-1)?.slice(7)).toEqual([LISTED]);
	});

	it("asks the node of a session it lists no longer whose log this machine keeps by the folder's name", async () => {
		logged();
		const { reading, calls } = here(
			(asked) =>
				asked === "sessions"
					? { Ok: { Sessions: [] } }
					: { [ITS_OWN]: { is: "carried", to: "heron" } },
			{ named: naming() },
		);

		expect(await reading.nodeSpeaks(FOLDER, [])).toBe(
			`the node says session ${ITS_OWN}, whose id ends as its name does, was carried to another machine`,
		);
		expect(calls.at(-1)?.slice(7)).toEqual([ITS_OWN]);
	});

	it("keeps the folder of a session the node says nothing of, where a handover on this machine says it was carried from here and hasn't come back", async () => {
		logged();
		const done = join(root, "workspaces", HYPHA, "handover", "kestrel");
		const forgets = () =>
			here(
				(asked) =>
					asked === "sessions"
						? { Ok: { Sessions: [] } }
						: { [ITS_OWN]: { is: "unknown" } },
				{ named: naming() },
			).reading.nodeSpeaks(FOLDER, []);

		expect(await forgets(), "with no handover").toBeUndefined();
		mkdirSync(done, { recursive: true });
		writeFileSync(
			join(done, `${ITS_OWN}.done.json`),
			JSON.stringify({ session: ITS_OWN, quest: HYPHA, cwd: "~", trees: [] }),
		);
		utimesSync(join(done, `${ITS_OWN}.done.json`), LEFT / 1000, LEFT / 1000);

		expect(await forgets()).toBe(
			`the node says nothing of session ${ITS_OWN}, whose id ends as its name does, and a handover on this machine (${HYPHA}) says it was carried from here on 2026-11-01T07:00:00.000Z and hasn't come back`,
		);
	});

	it("throws, which keeps the folder, where the node doesn't say which sessions it knows", async () => {
		const { reading } = here(() => ({ Err: "no such realm" }), {
			named: naming(),
		});

		await expect(reading.nodeSpeaks(FOLDER, [])).rejects.toThrow(
			"answered what isn't read here of which sessions it knows",
		);
	});

	it("throws, which keeps the folder, where no folder of session logs stands", async () => {
		rmSync(join(root, "logs"), { recursive: true });
		const { reading } = here(() => ({ Ok: { Sessions: [] } }), {
			named: naming(),
		});

		await expect(reading.nodeSpeaks(FOLDER, [])).rejects.toThrow(
			"or no folder of them stands, so which sessions began here isn't known",
		);
	});

	it("says what the pass's records say of a session that began under the folder, and nothing of a folder they name none under", () => {
		const spoken = `session ${LISTED} has a record here that was never closed`;
		const { reading } = here(() => ({}), {
			named: { ...naming(), under: new Map([[FOLDER, spoken]]) },
		});

		expect(reading.spokenUnder(FOLDER)).toBe(spoken);
		expect(reading.spokenUnder(join(root, "another"))).toBeUndefined();
	});

	it("throws where the pass read no session's record whole, asked of a session under the folder or of the node", async () => {
		const { reading, calls } = here(() => ({}));

		expect(() => reading.spokenUnder(FOLDER)).toThrow(
			"this pass read no session's record whole",
		);
		await expect(reading.nodeSpeaks(FOLDER, [])).rejects.toThrow(
			"this pass read no session's record whole",
		);
		expect(calls).toEqual([]);
	});

	it("throws where the records of who holds which tree can't be read", async () => {
		const file = join(root, "records");
		writeFileSync(file, "");
		const { reading } = here(() => ({}), { treeRecords: file });

		await expect(reading.held()).rejects.toThrow(
			`the tree records in ${file} couldn't be read (ENOTDIR`,
		);
	});

	it("reads a folder it just moved by when it was last written, and puts back one read as any other", async () => {
		const day = 24 * 60 * 60 * 1000;
		const old = new Date(Date.now() - 8 * day);
		mkdirSync(join(root, "lane"));
		utimesSync(join(root, "lane"), old, old);
		renameSync(join(root, "lane"), join(root, "aside"));
		const { reading } = here(() => ({}));
		const since = Date.now() - 7 * day;

		expect(await reading.newest(join(root, "aside"), since, true)).toEqual({
			at: old.getTime(),
			whole: true,
		});
		expect(await reading.newest(join(root, "aside"), since)).toMatchObject({
			whole: false,
		});
	});

	it("reads a folder's newest write by a walk of the folder itself, since the time asked", async () => {
		const folder = join(root, "lane");
		mkdirSync(join(folder, "deep"), { recursive: true });
		writeFileSync(join(folder, "deep", "file"), "written now\n");
		const { reading } = here(() => ({}));
		const day = 24 * 60 * 60 * 1000;

		expect(await reading.newest(folder, Date.now() - day)).toMatchObject({
			whole: false,
		});
		expect(await reading.newest(folder, Date.now() + day)).toMatchObject({
			whole: true,
		});
		expect(await reading.newest(join(root, "gone"), 0)).toHaveProperty(
			"unread",
		);
	});
});
