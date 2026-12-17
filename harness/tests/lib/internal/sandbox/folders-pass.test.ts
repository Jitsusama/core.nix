import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	realpathSync,
	renameSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { OPEN_FILES } from "../../../../lib/internal/carry/held-folder.ts";
import { removeTree } from "../../../../lib/internal/files/remove-tree.ts";
import {
	ageSandboxFolders,
	type SandboxPassAsk,
	sandboxCountedMark,
} from "../../../../lib/internal/sandbox/folders-pass.ts";
import { processFolderName } from "../../../../lib/internal/sandbox/strict-rules.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";

const DAY = 24 * 60 * 60 * 1000;

/**
 * Two sessions' ids, a process's name as this process's own is made,
 * and one of a pid namespace this process is not counted in.
 */
const GONE = "0a1b2c3d-0000-4000-8000-000000000001";
const OTHER = "0a1b2c3d-0000-4000-8000-000000000002";
const PID = processFolderName().replace(/\d+$/, "4242");
const FAR = "pid-7-4242";

/**
 * Whether this system names a process's open files, which is what
 * lets the pass hold a folder open and take from it. Where it names
 * none the pass only counts, so the cases that take are not run.
 */
const HOLDS = OPEN_FILES !== null && existsSync(OPEN_FILES);

describe.skipIf(!HOLDS)("the pass over the strict sandbox's folders", () => {
	const scratch = scratchFolder("folders-pass-");
	let home: string;
	let stamp: string;
	/** A moment thirty days on, so what a test makes is thirty days old. */
	let now: number;
	const tmp = (name = "") => join(home, ".cache/pi-sandbox/tmp", name);
	const gcloud = (name = "") => join(home, ".cache/pi-sandbox/gcloud", name);

	/** Makes `folder` holding `file`, eleven bytes long. */
	const left = (folder: string, file = "left"): string => {
		mkdirSync(join(folder, file, ".."), { recursive: true });
		writeFileSync(join(folder, file), "left behind");
		return folder;
	};

	/** Dates `path` as written a day before the pass. */
	const writtenYesterday = (path: string): void => {
		const at = new Date(now - DAY);
		utimesSync(path, at, at);
	};

	/**
	 * Says an earlier pass counted a folder that may go and ended, so
	 * the next one may take.
	 */
	const passedBefore = (): void => {
		writeFileSync(stamp, JSON.stringify({ began: 1, ended: 2 }));
		writeFileSync(sandboxCountedMark(stamp), JSON.stringify({ counted: 1 }));
	};

	/** The stamp as the last pass left it. */
	const stamped = (): Record<string, unknown> =>
		JSON.parse(readFileSync(stamp, "utf8"));

	const ask = (over: Partial<SandboxPassAsk> = {}): SandboxPassAsk => ({
		home,
		stamp,
		now,
		held: async () => "unheld",
		living: async () => new Set(),
		busy: async () => new Set(),
		runs: () => false,
		...over,
	});

	beforeEach(() => {
		home = realpathSync(scratch());
		stamp = join(home, "state", ".passed.json");
		mkdirSync(join(home, "state"));
		now = Date.now() + 30 * DAY;
	});

	it("takes none at a machine's first pass, counting what the next one takes", async () => {
		left(tmp(GONE));
		left(tmp(PID), "deep/within/left");

		const first = await ageSandboxFolders(ask());

		expect(first).toMatchObject({
			walked: true,
			first: true,
			taken: 0,
			listed: 2,
			bytes: 22,
		});
		expect(existsSync(tmp(GONE)), "the session's stands").toBe(true);
		expect(existsSync(tmp(PID)), "the process's stands").toBe(true);
		expect(stamped()).toMatchObject({ listed: 2, taken: 0, bytes: 22 });
		expect(typeof stamped().ended, "the first pass says it ended").toBe(
			"number",
		);

		const second = await ageSandboxFolders(ask({ now: now + 2 * DAY }));

		expect(second).toMatchObject({ walked: true, taken: 2, listed: 0 });
		expect(second.first, "the second is no first").toBeUndefined();
		expect(existsSync(tmp(GONE)), "the session's is gone").toBe(false);
		expect(existsSync(tmp(PID)), "the process's is gone").toBe(false);
		expect(existsSync(tmp()), "the folder they lay in stands").toBe(true);
	});

	it("takes nothing until a pass has counted a folder that may go, however many passes found none", async () => {
		left(tmp(GONE));
		const soon = Date.now();

		// Two passes with nothing a week unchanged: neither is the count
		// a taking may follow.
		const early = await ageSandboxFolders(ask({ now: soon + DAY }));
		await ageSandboxFolders(ask({ now: soon + 2.5 * DAY }));

		expect(early).toMatchObject({ first: true, listed: 0, recent: 1 });
		expect(
			existsSync(sandboxCountedMark(stamp)),
			"a pass that counted none leaves no mark",
		).toBe(false);

		const counts = await ageSandboxFolders(ask());

		expect(counts).toMatchObject({ first: true, taken: 0, listed: 1 });
		expect(existsSync(tmp(GONE)), "it stands a pass more").toBe(true);

		const takes = await ageSandboxFolders(ask({ now: now + 2 * DAY }));

		expect(takes).toMatchObject({ taken: 1, listed: 0 });
		expect(existsSync(tmp(GONE)), "it is gone").toBe(false);
	});

	it("only counts where the mark of a count is no file of its own", async () => {
		writeFileSync(stamp, JSON.stringify({ began: 1, ended: 2 }));
		symlinkSync(stamp, sandboxCountedMark(stamp));
		left(tmp(GONE));

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ first: true, taken: 0, listed: 1 });
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});

	// Root writes where a folder's mode refuses, so the stamp would be put.
	it.skipIf(process.getuid?.() === 0)(
		"only counts, and says why, where its start can't be stamped",
		async () => {
			passedBefore();
			left(tmp(GONE));
			chmodSync(join(home, "state"), 0o500);

			try {
				const passed = await ageSandboxFolders(ask());

				expect(passed).toMatchObject({
					countedOnly: true,
					taken: 0,
					listed: 1,
				});
				expect(passed.unstamped, "why it couldn't be stamped").toMatch(
					/EACCES|permission/i,
				);
				expect(existsSync(tmp(GONE)), "it stands").toBe(true);
			} finally {
				chmodSync(join(home, "state"), 0o700);
			}
		},
	);

	it("takes gcloud's settings of a session gone as it takes its temporary folder", async () => {
		passedBefore();
		left(gcloud(GONE), "logs/one.log");

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ taken: 1, bytes: 11 });
		expect(existsSync(gcloud(GONE)), "the settings are gone").toBe(false);
	});

	it("leaves a session's folder a roster holds, one on the mesh, and one whose rosters are unread", async () => {
		passedBefore();
		const mesh = "0a1b2c3d-0000-4000-8000-00000000000A";
		const unread = "0a1b2c3d-0000-4000-8000-00000000000b";
		for (const id of [GONE, OTHER, mesh, unread]) left(tmp(id));

		const passed = await ageSandboxFolders(
			ask({
				held: async (id) =>
					id === OTHER ? "held" : id === unread ? "unknown" : "unheld",
				living: async () => new Set([mesh.toLowerCase()]),
			}),
		);

		expect(passed).toMatchObject({ taken: 1, held: 2, unknown: 1 });
		expect(existsSync(tmp(GONE)), "the one nothing holds is gone").toBe(false);
		for (const id of [OTHER, mesh, unread]) {
			expect(existsSync(tmp(id)), id).toBe(true);
		}
	});

	it("leaves every session's folder where the mesh can't be read, and still takes a process's", async () => {
		passedBefore();
		left(tmp(GONE));
		left(tmp(PID));
		const asked: string[] = [];

		const passed = await ageSandboxFolders(
			ask({
				living: async () => undefined,
				held: async (id) => {
					asked.push(id);
					return "unheld";
				},
			}),
		);

		expect(passed).toMatchObject({ taken: 1, unknown: 1 });
		expect(existsSync(tmp(GONE)), "the session's stands").toBe(true);
		expect(existsSync(tmp(PID)), "the process's is gone").toBe(false);
		expect(asked, "no roster is asked of a process's name").toEqual([]);
	});

	it("leaves a folder where anything in it, however deep, changed within the days", async () => {
		passedBefore();
		left(tmp(GONE), "deep/within/left");
		writtenYesterday(join(tmp(GONE), "deep/within/left"));
		left(tmp(OTHER));
		writtenYesterday(tmp(OTHER));

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ taken: 0, recent: 2 });
		expect(existsSync(tmp(GONE)), "written deep within").toBe(true);
		expect(existsSync(tmp(OTHER)), "its own date").toBe(true);
	});

	it("leaves a folder a process stands in, and every one where the machine can't say", async () => {
		passedBefore();
		left(tmp(GONE));
		left(tmp(OTHER));

		const stood = await ageSandboxFolders(
			ask({ busy: async (paths) => new Set([paths[0] ?? ""]) }),
		);

		expect(stood).toMatchObject({ taken: 1, busy: 1 });

		left(tmp(GONE));
		left(tmp(OTHER));
		const unsaid = await ageSandboxFolders(
			ask({ now: now + 2 * DAY, busy: async () => undefined }),
		);

		expect(unsaid).toMatchObject({ taken: 0, unread: 2 });
		expect(existsSync(tmp(GONE)), "one stands").toBe(true);
		expect(existsSync(tmp(OTHER)), "and the other").toBe(true);
	});

	it("leaves a process's folder while one of its number runs where the pass can see", async () => {
		passedBefore();
		left(tmp(PID));
		left(tmp(FAR));
		const asked: number[] = [];

		const passed = await ageSandboxFolders(
			ask({
				runs: (pid) => {
					asked.push(pid);
					return true;
				},
			}),
		);

		expect(passed).toMatchObject({ taken: 1, busy: 1 });
		expect(asked, "only a number counted where this process is").toEqual([
			4242,
		]);
		expect(existsSync(tmp(PID)), "the one whose process runs").toBe(true);
		expect(existsSync(tmp(FAR)), "another namespace's, by its age").toBe(false);
	});

	it("asks of a folder by the place a process's link would name", async () => {
		passedBefore();
		left(tmp(GONE));
		let asked: readonly string[] = [];

		await ageSandboxFolders(
			ask({
				busy: async (paths) => {
					asked = paths;
					return new Set(paths);
				},
			}),
		);

		expect(asked).toEqual([tmp(GONE)]);
	});

	it("leaves what is no session's or process's folder: another name, a file, a link", async () => {
		passedBefore();
		left(tmp("0a1b-session"));
		left(tmp(".closed"));
		mkdirSync(tmp(), { recursive: true });
		writeFileSync(tmp(GONE), "a file");
		const elsewhere = left(join(home, "elsewhere"));
		symlinkSync(elsewhere, tmp(OTHER));

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ taken: 0, odd: 4 });
		expect(existsSync(join(elsewhere, "left")), "where the link leads").toBe(
			true,
		);
	});

	it("takes nothing through a link laid where the folders lie", async () => {
		passedBefore();
		const real = left(join(home, "real", GONE), "left");
		mkdirSync(join(home, ".cache/pi-sandbox"), { recursive: true });
		symlinkSync(join(home, "real"), tmp());

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ taken: 0, listed: 0, unread: 1 });
		expect(existsSync(join(real, "left")), "what the link leads to").toBe(true);
	});

	it("takes nothing through a link laid one folder above where the folders lie", async () => {
		passedBefore();
		const real = left(join(home, "real", "tmp", GONE), "left");
		mkdirSync(join(home, ".cache"), { recursive: true });
		symlinkSync(join(home, "real"), join(home, ".cache/pi-sandbox"));

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ taken: 0, listed: 0, unread: 1 });
		expect(existsSync(join(real, "left")), "what the link leads to").toBe(true);
	});

	it("leaves a folder made anew at its name after it was judged", async () => {
		passedBefore();
		left(tmp(GONE));

		const passed = await ageSandboxFolders(
			ask({
				// As its session would, resumed once the pass has judged.
				busy: async () => {
					removeTree(tmp(GONE));
					left(tmp(GONE), "written since");
					return new Set();
				},
			}),
		);

		expect(passed).toMatchObject({ taken: 0, recent: 1 });
		expect(existsSync(join(tmp(GONE), "written since")), "it stands").toBe(
			true,
		);
	});

	it("leaves a folder all of which was written long ago and changed within the days", async () => {
		passedBefore();
		left(tmp(GONE), "deep/left");
		// Written forty days back by its dates, which a copy keeps; each
		// was changed just now, which no writer can set.
		const long = new Date(Date.now() - 40 * DAY);
		for (const path of ["deep/left", "deep", ""]) {
			utimesSync(join(tmp(GONE), path), long, long);
		}

		const passed = await ageSandboxFolders(ask({ now: Date.now() + 3 * DAY }));

		expect(passed).toMatchObject({ taken: 0, recent: 1 });
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});

	it("takes a folder holding one its owner can't write", async () => {
		passedBefore();
		left(tmp(GONE), "mod@v1/pkg/left");
		chmodSync(join(tmp(GONE), "mod@v1/pkg"), 0o555);
		chmodSync(join(tmp(GONE), "mod@v1"), 0o555);

		try {
			const passed = await ageSandboxFolders(ask());

			expect(passed).toMatchObject({ taken: 1, stuck: 0 });
			expect(existsSync(tmp(GONE)), "it is gone").toBe(false);
		} finally {
			if (existsSync(join(tmp(GONE), "mod@v1"))) {
				chmodSync(join(tmp(GONE), "mod@v1"), 0o755);
				chmodSync(join(tmp(GONE), "mod@v1/pkg"), 0o755);
			}
		}
	});

	it("counts a folder that wouldn't go, names it, and charges it to the most a pass takes", async () => {
		passedBefore();
		left(tmp(OTHER));
		// A date changed can't be set, so the second is made a real moment later.
		await new Promise((made) => setTimeout(made, 30));
		left(tmp(GONE));
		const tried: string[] = [];

		const passed = await ageSandboxFolders(
			ask({
				most: { entries: 1, bytes: 1 },
				remove: (_folder, name) => {
					tried.push(name);
					throw new Error("it is held fast");
				},
			}),
		);

		expect(passed).toMatchObject({
			taken: 0,
			stuck: 1,
			stuckName: OTHER,
			full: true,
		});
		expect(tried, "the one after it is left for a later pass").toEqual([OTHER]);
	});

	it("stops once it has spent its minutes, and leaves the rest for a later pass", async () => {
		passedBefore();
		left(tmp(GONE));

		const passed = await ageSandboxFolders(ask({ spentMs: -1 }));

		expect(passed).toMatchObject({ taken: 0, full: true });
		expect(stamped()).toMatchObject({ full: true });
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});

	it("takes from the folder it held, whatever its name leads to by the taking", async () => {
		passedBefore();
		left(tmp(GONE));
		const decoy = left(join(home, "decoy", GONE));

		const passed = await ageSandboxFolders(
			ask({
				// As a fenced command would, once the pass has judged.
				busy: async () => {
					renameSync(tmp(), join(home, "moved"));
					symlinkSync(join(home, "decoy"), tmp());
					return new Set();
				},
			}),
		);

		expect(passed).toMatchObject({ taken: 1 });
		expect(existsSync(join(decoy, "left")), "where the link leads").toBe(true);
		expect(existsSync(join(home, "moved", GONE)), "the one judged").toBe(false);
	});

	it("only counts where the folder can be held by its name alone", async () => {
		passedBefore();
		left(tmp(GONE));

		const passed = await ageSandboxFolders(ask({ open: null }));

		expect(passed).toMatchObject({ taken: 0, listed: 1, bytes: 11 });
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});

	it("takes the longest unchanged first and stops at the most a pass takes", async () => {
		passedBefore();
		// A date changed can't be set, so each is made later than the one
		// before; five, named out of that order, so a folder's own listing
		// gives the oldest first by chance on few systems.
		const made = ["c", "a", "e", "b", "d"].map(
			(last) => `0a1b2c3d-0000-4000-8000-00000000000${last}`,
		);
		for (const id of made) {
			left(tmp(id));
			// A real pause: only time passing dates the next one later.
			await new Promise((next) => setTimeout(next, 30));
		}

		const passed = await ageSandboxFolders(
			ask({ most: { entries: 1, bytes: 1 } }),
		);

		expect(passed).toMatchObject({ taken: 1, full: true });
		expect(stamped()).toMatchObject({ taken: 1, full: true });
		expect(
			made.filter((id) => !existsSync(tmp(id))),
			"the one made first alone is gone",
		).toEqual([made[0]]);
	});

	it("walks nothing within a day of a pass that ended", async () => {
		left(tmp(GONE));
		writeFileSync(stamp, JSON.stringify({ began: now - 1000, ended: now }));

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({ walked: false, taken: 0 });
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});

	it("says why its asking failed, stamps no end, and only counts at the pass after", async () => {
		left(tmp(GONE));

		const failed = await ageSandboxFolders(
			ask({
				living: async () => {
					throw new Error("the mesh is away");
				},
			}),
		);

		expect(failed).toMatchObject({
			walked: true,
			taken: 0,
			listed: 0,
			failed: "the mesh is away",
		});
		expect(stamped().ended, "no stamp says it ended").toBeUndefined();

		const again = await ageSandboxFolders(ask({ now: now + 2 * DAY }));

		expect(again).toMatchObject({ first: true, taken: 0, listed: 1 });
		expect(existsSync(tmp(GONE)), "it stands").toBe(true);
	});

	it("walks where no sandbox ever made a folder, and takes nothing", async () => {
		passedBefore();

		const passed = await ageSandboxFolders(ask());

		expect(passed).toMatchObject({
			walked: true,
			taken: 0,
			unknown: 0,
			unread: 0,
		});
	});
});
