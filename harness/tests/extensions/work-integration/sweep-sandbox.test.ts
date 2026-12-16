import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type SandboxPassAsking,
	sandboxPassLine,
} from "../../../extensions/work-integration/sweep-sandbox.ts";

const DAY = 24 * 60 * 60 * 1000;
const GONE = "0a1b2c3d-0000-4000-8000-000000000001";
const HELD = "0a1b2c3d-0000-4000-8000-000000000002";

describe("the sweeper's line for the strict sandbox's folders", () => {
	let home: string;
	const tmp = (name: string) => join(home, ".cache/pi-sandbox/tmp", name);

	/** A run at a moment that may carry a pass, thirty days on. */
	const asking = (
		over: Partial<SandboxPassAsking> = {},
	): SandboxPassAsking => ({
		began: Date.now(),
		env: {},
		onCall: async () => false,
		away: true,
		links: [],
		...over,
		pass: {
			home,
			stamp: join(home, "state", ".passed.json"),
			now: Date.now() + 30 * DAY,
			held: async (id) => (id === HELD ? "held" : "unheld"),
			living: async () => new Set(),
			busy: async () => new Set(),
			runs: () => false,
			...over.pass,
		},
	});

	beforeEach(() => {
		home = realpathSync(mkdtempSync(join(tmpdir(), "sweep-sandbox-")));
		mkdirSync(join(home, "state"));
		for (const id of [GONE, HELD]) {
			mkdirSync(tmp(id), { recursive: true });
			writeFileSync(join(tmp(id), "left"), "left behind");
		}
	});
	afterEach(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it("says what a machine's first pass counted, then what the next took and left", async () => {
		expect(await sandboxPassLine(asking())).toBe(
			"sandbox folders: this machine's first pass takes none: 1 may go, " +
				"holding 11 bytes, and a pass after this one takes them; " +
				"left: held by a roster or on the mesh 1; " +
				"a roster, the mesh, the processes or the folder unread 0; " +
				"changed within seven days 0; a process in it 0; " +
				"not a session's or a process's own folder 0; wouldn't go 0",
		);
		expect(existsSync(tmp(GONE)), "the first pass took none").toBe(true);

		expect(
			await sandboxPassLine(asking({ pass: { now: Date.now() + 32 * DAY } })),
		).toBe(
			"sandbox folders: took 1, holding 11 bytes; " +
				"left: held by a roster or on the mesh 1; " +
				"a roster, the mesh, the processes or the folder unread 0; " +
				"changed within seven days 0; a process in it 0; " +
				"not a session's or a process's own folder 0; wouldn't go 0",
		);
		expect(existsSync(tmp(GONE)), "the one nothing holds is gone").toBe(false);
		expect(existsSync(tmp(HELD)), "the one a roster holds stands").toBe(true);
	});

	it("takes none within a day of a pass, and says so", async () => {
		await sandboxPassLine(asking());

		expect(await sandboxPassLine(asking())).toBe(
			"sandbox folders: none taken this run: a pass began within a day",
		);
	});

	it("takes none while the person is on a call, nor outside its hours while they are here", async () => {
		expect(await sandboxPassLine(asking({ onCall: async () => true }))).toBe(
			"sandbox folders: none taken this run: the person is on a call",
		);
		expect(
			await sandboxPassLine(
				asking({ away: false, began: Date.UTC(2026, 11, 16, 15, 0) }),
			),
		).toBe(
			"sandbox folders: none taken this run: this sweep began at 15:00Z, " +
				"outside 06:00Z to 10:00Z, and the person is not away",
		);
		expect(existsSync(join(home, "state", ".passed.json")), "no pass").toBe(
			false,
		);
	});

	it("says where it passed with no way to see a call, and where the asking failed", async () => {
		expect(
			await sandboxPassLine(asking({ onCall: async () => undefined })),
		).toMatch(/; whether the person is on a call couldn't be asked$/);
		expect(
			await sandboxPassLine(
				asking({
					onCall: async () => {
						throw new Error("no watcher");
					},
				}),
			),
		).toBe(
			"sandbox folders: none taken this run: the pass failed (no watcher)",
		);
	});

	it("only counts where the folder can be held by its name alone", async () => {
		await sandboxPassLine(asking());

		expect(
			await sandboxPassLine(
				asking({ pass: { now: Date.now() + 32 * DAY, open: null } }),
			),
		).toMatch(
			/^sandbox folders: none taken, since the folder they lie in can't be held open on this system: 1 may go, holding 11 bytes; left: /,
		);
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});
});
