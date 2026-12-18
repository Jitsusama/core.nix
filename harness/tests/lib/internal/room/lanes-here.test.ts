/**
 * What the sweep of session folders reads of the machine itself:
 * what keeps a folder from a take whoever's it is, a mount lying in
 * it and tree records that can't be read; who the tree records say
 * holds which tree, thrown where any didn't read or the records
 * changed meanwhile; the sessions this machine keeps a log of, in
 * each folder pi may keep them in, thrown where none stands; which
 * session a handover here marks as carried away; and a folder's
 * bytes, counted for a while and said to be more where the count
 * stopped.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	heldNow,
	heldUnread,
	leftHere,
	loggedIds,
	mountedUnder,
	sizing,
} from "../../../../lib/internal/room/lanes-here.ts";

const FOLDER = "/room/trees/aaaaaa-1205082752-3b885b54";
const NAMED = "/room/trees/aaaaaa-1210011829-92a86aed";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "lanes-here-"));
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

describe("a mount lying in a folder, which a take would empty", () => {
	const table = (...points: string[]) =>
		points
			.map((point) => `36 25 0:32 / ${point} rw,relatime - tmpfs tmpfs rw`)
			.join("\n");

	it("keeps the folder it lies under, and the folder it is", () => {
		const mounts = () => table("/", `${FOLDER}/repo/mnt`, NAMED);

		expect(mountedUnder(FOLDER, mounts)).toBe(
			`a mount lies in it at ${FOLDER}/repo/mnt, which a take would empty`,
		);
		expect(mountedUnder(NAMED, mounts)).toContain(`at ${NAMED},`);
	});

	it("reads a mount point as the table writes a space in one", () => {
		expect(
			mountedUnder(FOLDER, () => table(`${FOLDER}/my\\040disk`)),
		).toContain(`at ${FOLDER}/my disk,`);
	});

	it("keeps no folder for a mount beside it or over it", () => {
		expect(
			mountedUnder(FOLDER, () => table("/", "/room", `${FOLDER}-more`)),
		).toBeUndefined();
	});

	it("keeps the folder where the mounts can't be read", () => {
		expect(
			mountedUnder(FOLDER, () => {
				throw new Error("EACCES: permission denied");
			}),
		).toContain("this machine's mounts couldn't be read (EACCES");
	});
});

describe("the records of who holds which tree, before a take", () => {
	it("keep no folder where none was ever written", () => {
		expect(heldUnread(join(root, "never"))).toBeUndefined();
	});

	it("keep no folder where they can be listed", () => {
		expect(heldUnread(root)).toBeUndefined();
	});

	it("keep every folder where they can't be listed", () => {
		const file = join(root, "records");
		writeFileSync(file, "");

		expect(heldUnread(file)).toContain(
			`the tree records in ${file} couldn't be read (ENOTDIR`,
		);
	});
});

describe("who the tree records say holds which tree, read whole for a folder no record speaks for", () => {
	const SESSION = "019c2f6e-8f0a-7a55-9a6e-3d5d3b885b54";

	/** A record as the work tool writes one, of the tree at `path`. */
	const record = (path: string, sessions?: readonly string[]) =>
		JSON.stringify({
			path,
			providerId: "git",
			identity: { key: "github:owner/repo" },
			...(sessions === undefined ? {} : { sessions }),
		});

	it("are none where none was ever written", async () => {
		expect(await heldNow(join(root, "never"))).toEqual([]);
	});

	it("name each tree with the sessions that hold it, standing or not, and none for a record naming nobody", async () => {
		writeFileSync(
			join(root, "one.json"),
			record(`${FOLDER}/work/trees/one`, [SESSION]),
		);
		writeFileSync(join(root, "two.json"), record(`${NAMED}/src`));

		const held = await heldNow(root);

		expect([...held].sort((a, b) => a.path.localeCompare(b.path))).toEqual([
			{ path: `${FOLDER}/work/trees/one`, sessions: [SESSION] },
			{ path: `${NAMED}/src`, sessions: [] },
		]);
	});

	it("are thrown where they can't be listed", async () => {
		const file = join(root, "records");
		writeFileSync(file, "");

		await expect(heldNow(file)).rejects.toThrow(
			`the tree records in ${file} couldn't be read (ENOTDIR`,
		);
	});

	it("are thrown where a record among them didn't read, as one half written", async () => {
		writeFileSync(join(root, "one.json"), record(`${FOLDER}/src`, [SESSION]));
		writeFileSync(join(root, "half.json"), '{"path": "/room/tr');

		await expect(heldNow(root)).rejects.toThrow(
			`1 of the 2 tree records in ${root} didn't read, so who holds a tree in it isn't known`,
		);
	});

	it("are thrown where a record came or went while they were read, which the reading may have passed", async () => {
		writeFileSync(join(root, "one.json"), record(`${FOLDER}/src`, [SESSION]));
		const meanwhile = async () => {
			writeFileSync(join(root, "two.json"), record(`${NAMED}/src`));
			return { trees: [{ path: `${FOLDER}/src` }, { path: `${NAMED}/src` }] };
		};

		await expect(heldNow(root, meanwhile)).rejects.toThrow(
			`the tree records in ${root} changed while they were read, so who holds a tree in it isn't known this pass`,
		);
	});
});

describe("the sessions this machine keeps a log of", () => {
	const ONE = "019c2f6e-8f0a-7a55-9a6e-3d5d3b885b54";
	const TWO = "01a24551-25de-7528-af05-ab0092a86aed";
	const CARRIED = "01a25d87-c885-7bb6-b577-9c3e3b885b54";
	const log = (id: string, day = "05") =>
		`2026-12-${day}T08-27-52-000Z_${id}.jsonl`;

	it("are named by each log, beside the others, in a folder named for where its session began or one further down, where a carried session's lies, once each and in lower case", async () => {
		const began = join(root, "--room-trees-aaaaaa--");
		const carried = join(root, "carried", "--room-trees-bbbbbb--");
		mkdirSync(began);
		mkdirSync(carried, { recursive: true });
		writeFileSync(join(root, log(ONE)), "");
		writeFileSync(join(began, log(TWO, "10")), "");
		writeFileSync(join(began, log(TWO.toUpperCase(), "11")), "");
		writeFileSync(join(carried, log(CARRIED)), "");
		writeFileSync(join(began, "notes.md"), "");
		writeFileSync(join(root, `${ONE}.json`), "");

		expect((await loggedIds(root)).sort()).toEqual([ONE, TWO, CARRIED].sort());
	});

	it("are those of the folder pi is told to keep them in and of the account's own, both, where none is named", async () => {
		const told = join(root, "told");
		const own = join(root, "home", ".pi", "agent", "sessions");
		mkdirSync(told);
		mkdirSync(own, { recursive: true });
		writeFileSync(join(told, log(ONE)), "");
		writeFileSync(join(own, log(TWO)), "");
		const env = {
			HOME: join(root, "home"),
			PI_CODING_AGENT_SESSION_DIR: told,
		};

		expect((await loggedIds(undefined, env)).sort()).toEqual([ONE, TWO].sort());
	});

	it("are thrown where no folder of logs stands: a machine that began a session keeps one", async () => {
		const never = join(root, "never");

		await expect(loggedIds(never)).rejects.toThrow(
			`the session logs in ${never} weren't read whole, or no folder of them stands, so which sessions began here isn't known`,
		);
	});

	it.each([
		["can't be listed", (logs: string) => writeFileSync(logs, "")],
		[
			"hold a link to a folder, which may hold logs nobody looked at",
			(logs: string) => {
				mkdirSync(logs);
				symlinkSync(root, join(logs, "--elsewhere--"));
			},
		],
	])("are thrown where the logs %s", async (_how, lay) => {
		const logs = join(root, "logs");
		lay(logs);

		await expect(loggedIds(logs)).rejects.toThrow(
			`the session logs in ${logs} weren't read whole`,
		);
	});
});

describe("a session a handover on this machine marks as carried from it", () => {
	const SESSION = "019c2f6e-8f0a-7a55-9a6e-3d5d3b885b54";
	const HYPHA = "QEST-20261107-CARRY4";
	const LEFT = Date.parse("2026-11-01T07:00:00.000Z");
	const NOW = LEFT + 45 * 24 * 60 * 60 * 1000;

	/** A file at `path`, last written at `at`, holding `said`. */
	function written(path: string, at: number, said: unknown) {
		mkdirSync(join(path, ".."), { recursive: true });
		writeFileSync(path, JSON.stringify(said));
		utimesSync(path, at / 1000, at / 1000);
	}

	/** The done file a carry of the session from this machine wrote. */
	const done = (workspaces: string, machine = "kestrel") =>
		written(
			join(workspaces, HYPHA, "handover", machine, `${SESSION}.done.json`),
			LEFT,
			{ session: SESSION, quest: HYPHA, cwd: "~", trees: [] },
		);

	const left = (workspaces: string) =>
		leftHere({ workspaces, here: "kestrel", now: () => NOW });

	it("is said to have left, with the hypha and when, however long ago", () => {
		done(root);

		expect(left(root)(SESSION)).toBe(
			`a handover on this machine (${HYPHA}) says it was carried from here on 2026-11-01T07:00:00.000Z and hasn't come back`,
		);
	});

	it("is none that came back since, by an arrival recorded here", () => {
		done(root);
		written(join(root, HYPHA, "arrivals", `${SESSION}.json`), LEFT + 1000, {
			whole: true,
		});

		expect(left(root)(SESSION)).toBeUndefined();
	});

	it("is none a handover names for another machine, nor one no hypha's scratch was ever kept for", () => {
		done(root, "heron");

		expect(left(root)(SESSION)).toBeUndefined();
		expect(left(join(root, "never"))(SESSION)).toBeUndefined();
	});

	it("is thrown where the hyphae's scratch folders are there and can't be listed", () => {
		const closed = join(root, "workspaces");
		done(closed);
		chmodSync(closed, 0o000);

		try {
			expect(() => left(closed)(SESSION)).toThrow("EACCES");
		} finally {
			chmodSync(closed, 0o700);
		}
	});
});

describe("the bytes a folder holds, counted for the list", () => {
	/** A folder holding two files, one a folder down. */
	function holding() {
		const folder = join(root, "lane");
		mkdirSync(join(folder, "deep"), { recursive: true });
		writeFileSync(join(folder, "one.bin"), "x".repeat(5000));
		writeFileSync(join(folder, "deep", "two.bin"), "y".repeat(3000));
		return folder;
	}

	it("are all it holds where the count reached its end", async () => {
		const counted = await sizing()(holding());

		expect(counted).toMatchObject({ more: false });
		expect(counted.bytes).toBeGreaterThanOrEqual(8000);
	});

	it("are said to be more where the count ran past its time", async () => {
		let clock = 0;
		const now = () => {
			clock += 30_000;
			return clock;
		};

		expect(await sizing(now)(holding())).toMatchObject({ more: true });
	});

	it("are said to be more where the folder can't be listed", async () => {
		expect(await sizing()(join(root, "gone"))).toEqual({
			bytes: 0,
			more: true,
		});
	});
});
