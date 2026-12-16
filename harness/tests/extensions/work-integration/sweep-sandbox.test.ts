import {
	chmodSync,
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
	heldByARoster,
	type SandboxPassAsking,
	sandboxPassLine,
	sessionsOnTheMesh,
} from "../../../extensions/work-integration/sweep-sandbox.ts";
import { OPEN_FILES } from "../../../lib/internal/carry/held-folder.ts";

const DAY = 24 * 60 * 60 * 1000;
const GONE = "0a1b2c3d-0000-4000-8000-000000000001";
const HELD = "0a1b2c3d-0000-4000-8000-000000000002";

/** Whether this system names open files, without which a pass only counts. */
const HOLDS = OPEN_FILES !== null && existsSync(OPEN_FILES);

describe.skipIf(!HOLDS)(
	"the sweeper's line for the strict sandbox's folders",
	() => {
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

		it("says what a machine's first count held, then what the next pass took and left", async () => {
			expect(
				await sandboxPassLine(asking({ pass: { now: Date.now() + DAY } })),
				"a pass that finds none a week unchanged",
			).toBe(
				"sandbox folders: no pass here has counted one that may go, so this " +
					"one takes none: none may go yet; " +
					"left: held by a roster or on the mesh 1; " +
					"a roster or the mesh unread 0; " +
					"the processes or the folder unread 0; " +
					"changed within seven days 1; a process in it 0; " +
					"not a session's or a process's own folder 0; couldn't be removed 0",
			);
			expect(await sandboxPassLine(asking())).toBe(
				"sandbox folders: no pass here has counted one that may go, so this " +
					"one takes none: 1 may go, holding 11 bytes, and a pass after this " +
					"one takes them; " +
					"left: held by a roster or on the mesh 1; " +
					"a roster or the mesh unread 0; " +
					"the processes or the folder unread 0; " +
					"changed within seven days 0; a process in it 0; " +
					"not a session's or a process's own folder 0; couldn't be removed 0",
			);
			expect(existsSync(tmp(GONE)), "the counting pass took none").toBe(true);

			expect(
				await sandboxPassLine(asking({ pass: { now: Date.now() + 32 * DAY } })),
			).toBe(
				"sandbox folders: took 1, holding 11 bytes; " +
					"left: held by a roster or on the mesh 1; " +
					"a roster or the mesh unread 0; " +
					"the processes or the folder unread 0; " +
					"changed within seven days 0; a process in it 0; " +
					"not a session's or a process's own folder 0; couldn't be removed 0",
			);
			expect(existsSync(tmp(GONE)), "the one nothing holds is gone").toBe(
				false,
			);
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

		it("says a pass whose asking of the machine failed, and what a folder that wouldn't go was", async () => {
			expect(
				await sandboxPassLine(
					asking({
						pass: {
							busy: async () => {
								throw new Error("the processes\ncan't be read");
							},
						},
					}),
				),
			).toBe(
				"sandbox folders: none taken this run: the pass failed (the processes can't be read)",
			);
			await sandboxPassLine(asking({ pass: { now: Date.now() + 32 * DAY } }));

			expect(
				await sandboxPassLine(
					asking({
						pass: {
							now: Date.now() + 34 * DAY,
							spentMs: 60_000,
							most: { entries: 1, bytes: 1 },
							remove: () => {
								throw new Error("it is held fast");
							},
						},
					}),
				),
			).toMatch(
				new RegExp(
					`^sandbox folders: took 0, holding 0 bytes; left: .*; couldn't be removed 1, the first ${GONE}`,
				),
			);
		});

		// Root writes where a folder's mode refuses, so the stamp would be put.
		it.skipIf(process.getuid?.() === 0)(
			"says a pass that only counted since its start couldn't be stamped",
			async () => {
				await sandboxPassLine(asking());
				chmodSync(join(home, "state"), 0o500);

				try {
					expect(
						await sandboxPassLine(
							asking({ pass: { now: Date.now() + 32 * DAY } }),
						),
					).toMatch(
						/^sandbox folders: none taken, since the pass's start couldn't be stamped \(.*(EACCES|permission).*\): 1 may go, holding 11 bytes; left: /,
					);
					expect(existsSync(tmp(GONE)), "it stands").toBe(true);
				} finally {
					chmodSync(join(home, "state"), 0o700);
				}
			},
		);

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
	},
);

describe("what the pass reads of the mesh and the rosters", () => {
	let top: string;
	const PARSED = "0a1b2c3d-0000-4000-8000-00000000000a";
	const TORN = "0A1B2C3D-0000-4000-8000-00000000000B";

	beforeEach(() => {
		top = realpathSync(mkdtempSync(join(tmpdir(), "sweep-sandbox-mesh-")));
	});
	afterEach(() => {
		rmSync(top, { recursive: true, force: true });
	});

	it("holds a session whose presence stands and can't be read as one, beside those on the mesh", async () => {
		const presence = join(top, "presence");
		mkdirSync(presence);
		writeFileSync(join(presence, `${TORN}.json`), "{ torn");
		writeFileSync(join(presence, "notes.txt"), "no presence");

		const ids = await sessionsOnTheMesh({
			realmsUnlisted: () => undefined,
			folders: () => [presence, join(top, "no-such-realm")],
			present: async () => [{ session: PARSED.toUpperCase() }],
		});

		expect([...(ids ?? [])].sort()).toEqual([PARSED, TORN.toLowerCase()]);
	});

	it("reads nothing of the mesh where a realm may be left out, or its reading fails", async () => {
		const whole = { folders: () => [], present: async () => [] };

		expect(
			await sessionsOnTheMesh({
				...whole,
				realmsUnlisted: () => "a realm is a link",
			}),
		).toBeUndefined();
		expect(
			await sessionsOnTheMesh({
				...whole,
				realmsUnlisted: () => undefined,
				present: async () => {
					throw new Error("the mesh is away");
				},
			}),
		).toBeUndefined();
	});

	// Root lists a folder whatever its mode.
	it.skipIf(process.getuid?.() === 0)(
		"reads nothing of the mesh where a folder of presences can't be listed",
		async () => {
			const presence = join(top, "presence");
			mkdirSync(presence);
			chmodSync(presence, 0o000);

			try {
				expect(
					await sessionsOnTheMesh({
						realmsUnlisted: () => undefined,
						folders: () => [presence],
						present: async () => [],
					}),
				).toBeUndefined();
			} finally {
				chmodSync(presence, 0o700);
			}
		},
	);

	it("reads a session as held by no roster on a machine no host kept one on", async () => {
		expect(await heldByARoster(GONE, [join(top, "no-rosters")])).toBe("unheld");
	});
});
