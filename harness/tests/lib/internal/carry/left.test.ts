/**
 * Whether each session a machine holds left it by a carry, as a judge
 * of that machine's stop is answered (lib/internal/carry/left.ts):
 * the answers `pi-carry left`'s own tests don't reach, which need a
 * clock held still, a record that says a carry failed, or a scratch
 * that can't be read.
 */

import { chmodSync, mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	CAME_BACK,
	CARRY_FAILED,
	leftHere,
	NEVER_CARRIED,
	NOTHING_HERE,
} from "../../../../lib/internal/carry/left.ts";
import {
	arrived,
	done,
	failed,
	HERE,
	LEFT,
	NOW,
	OTHER,
	QUEST,
	SESSION,
	writtenAt,
} from "./support/failed-carry.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => {
	for (const shut of shutFolders.splice(0)) chmodSync(shut, 0o700);
	removeAll(made);
});

/** Each folder a case shut, opened again so it can be taken out. */
const shutFolders: string[] = [];

/** A quest's scratch in `workspaces` that this account can't open. */
function shut(workspaces: string, quest: string): void {
	const scratch = join(workspaces, quest);
	mkdirSync(scratch, { recursive: true });
	chmodSync(scratch, 0o000);
	shutFolders.push(scratch);
}

/** Root opens what a mode shuts, so a case that shuts one can't run as it. */
const root = process.getuid?.() === 0;

/** A pid no process on a machine has, being past the most one may. */
const NO_PROCESS = 0x7fffffff;

/**
 * A carry staged for `quest` whose record names `owner`, run by the
 * process `pid` on `machine`: another machine's unless one is named,
 * which reads as still running.
 */
function stagedFor(
	workspaces: string,
	owner: string,
	by: { readonly machine?: string; readonly pid?: number } = {},
	quest = QUEST,
): void {
	writtenAt(
		join(workspaces, ".carrying", quest, `carrying-${owner}`, ".carry.json"),
		LEFT,
		JSON.stringify({
			into: join(workspaces, quest, "handover", HERE),
			owner,
			machine: by.machine ?? HERE,
			pid: by.pid ?? 1,
			placed: [],
		}),
	);
}

/** The log pi keeps of `session` in `sessions`, last written at `at`. */
function logIn(sessions: string, at: number, session = SESSION): string {
	const log = join(
		sessions,
		"--src-app--",
		`2026-11-07T20-00_${session}.jsonl`,
	);
	mkdirSync(join(log, ".."), { recursive: true });
	writeFileSync(log, "");
	utimesSync(log, at / 1000, at / 1000);
	return log;
}

/** What is said of the sessions `workspaces` and `sessions` hold. */
const left = (
	workspaces: string,
	sessions?: string,
	only?: string,
	now = NOW,
) =>
	leftHere({
		workspaces,
		sessions,
		here: HERE,
		now,
		...(only === undefined ? {} : { only }),
	});

describe("whether each session a machine holds left it by a carry", () => {
	it("says no of one that came back since, and why", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		arrived(workspaces, LEFT + 60_000, OTHER);

		expect(left(workspaces)).toEqual({
			lines: [{ session: SESSION, left: "no", why: CAME_BACK }],
			unread: [],
		});
	});

	it("says no of one whose only carry its node said failed before anything started", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		failed(workspaces, LEFT);

		expect(left(workspaces)).toEqual({
			lines: [{ session: SESSION, left: "no", why: CARRY_FAILED }],
			unread: [],
		});
	});

	it("names a session by a done file alone, where pi keeps no log of it here", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);

		expect(left(workspaces, join(workspaces, "no-such-store"))).toEqual({
			lines: [
				{
					session: SESSION,
					left: "flight",
					quests: [QUEST],
					at: new Date(LEFT).toISOString(),
				},
			],
			unread: [],
		});
	});

	// A done file that stands and isn't believed is no proof it never
	// left: a clock set back, or a newer harness's field, has it so.
	it("gives no line for a session whose done file stands and isn't believed", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, NOW + 5 * 60_000);

		expect(left(workspaces)).toEqual({
			lines: [],
			unread: [
				`${SESSION}: a done file here is named for it and doesn't read as a carry of it`,
			],
		});
	});

	// Its first done file still stands while it is packed again.
	it("says carrying of one that came back and whose next carry is staged", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		arrived(workspaces, LEFT + 60_000);
		stagedFor(workspaces, SESSION);

		expect(left(workspaces)).toEqual({
			lines: [{ session: SESSION, left: "carrying", quests: [QUEST] }],
			unread: [],
		});
	});

	it("reads a staged carry whose process is gone from this machine as none under way", () => {
		const workspaces = folder(made, "workspaces");
		const sessions = folder(made, "sessions");
		logIn(sessions, LEFT);
		stagedFor(workspaces, SESSION, { machine: hostname(), pid: NO_PROCESS });

		expect(left(workspaces, sessions)).toEqual({
			lines: [{ session: SESSION, left: "no", why: NEVER_CARRIED }],
			unread: [],
		});
	});

	// An id may hold a dot, and a done file's name is the id and more.
	it("tells a session from one whose id is its own and a dot more", () => {
		const workspaces = folder(made, "workspaces");
		const sessions = folder(made, "sessions");
		const short = SESSION.slice(0, SESSION.indexOf("-"));
		const long = `${short}.more`;
		logIn(sessions, LEFT - 60_000, short);
		logIn(sessions, LEFT - 60_000, long);
		writtenAt(
			join(workspaces, QUEST, "handover", HERE, `${long}.done.json`),
			LEFT,
			JSON.stringify({ session: long, quest: QUEST, cwd: "~", trees: [] }),
		);

		expect(left(workspaces, sessions).lines).toEqual([
			{ session: short, left: "no", why: NEVER_CARRIED },
			{
				session: long,
				left: "flight",
				quests: [QUEST],
				at: new Date(LEFT).toISOString(),
			},
		]);
	});

	// A quest's own carry writes a done file named for the quest:
	// it is no session's.
	it("reads a hypha's own done file as no session's", () => {
		const workspaces = folder(made, "workspaces");
		const into = join(workspaces, QUEST, "handover", HERE);
		writtenAt(join(into, `${QUEST}.done.json`), LEFT);

		expect(left(workspaces)).toEqual({ lines: [], unread: [] });
	});

	// It carries the quest's resting sessions in turn, and one it
	// hasn't reached has nothing staged or handed that names it.
	it("says a hypha's own carry that is under way, since a session it hasn't reached reads no", () => {
		const workspaces = folder(made, "workspaces");
		const sessions = folder(made, "sessions");
		logIn(sessions, LEFT);
		stagedFor(workspaces, QUEST);

		expect(left(workspaces, sessions)).toEqual({
			lines: [{ session: SESSION, left: "no", why: NEVER_CARRIED }],
			unread: [
				`${QUEST}: a carry of the hypha's own is under way, and a session it hasn't reached yet reads no`,
			],
		});
	});

	it("says nothing of a hypha's own staged carry whose process is gone from this machine", () => {
		const workspaces = folder(made, "workspaces");
		stagedFor(workspaces, QUEST, { machine: hostname(), pid: NO_PROCESS });

		expect(left(workspaces)).toEqual({ lines: [], unread: [] });
	});

	// Asked from an environment that names another place than the
	// sessions ran in, every one of them would read as never carried.
	it("answers nothing where no scratch folders are and pi keeps logs here", () => {
		const sessions = folder(made, "sessions");
		const nowhere = join(sessions, "no-such-root");
		logIn(sessions, LEFT);

		expect(left(nowhere, sessions)).toEqual({
			lines: [],
			unread: [
				`the hyphae's scratch folders: none is at ${JSON.stringify(nowhere)}, though pi keeps sessions' logs here`,
			],
		});
	});

	it("answers none where neither scratch folders nor logs are", () => {
		const sessions = folder(made, "sessions");

		expect(left(join(sessions, "no-such-root"), sessions)).toEqual({
			lines: [],
			unread: [],
		});
	});

	it("says a staged carry that names no session, and still answers the rest", () => {
		const workspaces = folder(made, "workspaces");
		const sessions = folder(made, "sessions");
		logIn(sessions, LEFT);
		mkdirSync(join(workspaces, ".carrying", QUEST, "carrying-begun"), {
			recursive: true,
		});

		expect(left(workspaces, sessions)).toEqual({
			lines: [{ session: SESSION, left: "no", why: NEVER_CARRIED }],
			unread: [`${QUEST}: a carry staged for it names no session`],
		});
	});

	describe.skipIf(root)("beside a hypha's scratch that can't be read", () => {
		it("says which, and answers a session gone whose log here is older than its leaving", () => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			// The log is made as this case runs, which no case can set, so
			// the leaving is an hour on from that, and asked of later still.
			const leaving = Date.now() + 3_600_000;
			logIn(sessions, leaving - 60_000);
			done(workspaces, leaving);
			shut(workspaces, OTHER);

			const said = left(workspaces, sessions, undefined, leaving + 600_000);

			expect(said.lines).toEqual([
				{
					session: SESSION,
					left: "flight",
					quests: [QUEST],
					at: new Date(leaving).toISOString(),
				},
			]);
			expect(said.unread).toEqual([
				`${OTHER}: a carry's record can't be read: EACCES, at ${JSON.stringify(join(workspaces, OTHER))}`,
			]);
		});

		// The shut scratch may hold its arrival back here, which placed
		// this log: said gone, the machine would be stopped under it.
		it("gives no line for a session gone whose log here was placed since", () => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			// The log is made as this case runs, which no case can set, so
			// the leaving is an hour before that, on any clock.
			const leaving = Date.now() - 3_600_000;
			logIn(sessions, leaving + 5 * 60_000);
			done(workspaces, leaving);
			shut(workspaces, OTHER);

			const said = left(workspaces, sessions, SESSION, leaving + 600_000);

			expect(said.lines).toEqual([]);
			expect(said.unread).toEqual([
				`${SESSION}: its log here was placed since it left, and a hypha's scratch that can't be read may hold its arrival back`,
			]);
		});

		it("answers one session asked of alone without failing, where it is read as gone", () => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			const leaving = Date.now() + 3_600_000;
			logIn(sessions, leaving - 60_000);
			done(workspaces, leaving);
			shut(workspaces, OTHER);

			expect(left(workspaces, sessions, SESSION, leaving + 600_000)).toEqual({
				lines: [
					{
						session: SESSION,
						left: "flight",
						quests: [QUEST],
						at: new Date(leaving).toISOString(),
					},
				],
				unread: [],
			});
		});

		// Its only done file may lie in the shut scratch: a bare no would
		// have a judge take a session in flight for one never carried.
		it("says which beside the no of one session asked of alone, whose done file it may hold", () => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			logIn(sessions, LEFT);
			shut(workspaces, OTHER);

			expect(left(workspaces, sessions, SESSION)).toEqual({
				lines: [{ session: SESSION, left: "no", why: NEVER_CARRIED }],
				unread: [
					`${OTHER}: a carry's record can't be read: EACCES, at ${JSON.stringify(join(workspaces, OTHER))}`,
				],
			});
		});

		// A folder another account owns and this one can't open was never
		// this account's to write in, so no carry of its sessions lies there.
		it("passes over one that is another account's, and fails nothing for it", () => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			logIn(sessions, LEFT);
			shut(workspaces, OTHER);

			const said = leftHere({
				workspaces,
				sessions,
				here: HERE,
				now: NOW,
				account: (process.getuid?.() ?? 0) + 1,
			});

			expect(said).toEqual({
				lines: [{ session: SESSION, left: "no", why: NEVER_CARRIED }],
				unread: [],
				passed: [
					`${OTHER}: another account's folder that this one can't open, at ${JSON.stringify(join(workspaces, OTHER))}`,
				],
			});
		});

		it("says which beside the no of a session nothing here names", () => {
			const workspaces = folder(made, "workspaces");
			shut(workspaces, OTHER);

			expect(left(workspaces, undefined, SESSION)).toEqual({
				lines: [{ session: SESSION, left: "no", why: NOTHING_HERE }],
				unread: [
					`${OTHER}: a carry's record can't be read: EACCES, at ${JSON.stringify(join(workspaces, OTHER))}`,
				],
			});
		});
	});

	it.skipIf(root)(
		"answers nothing where the hyphae's scratch folders can't be listed",
		() => {
			const workspaces = folder(made, "workspaces");
			done(workspaces, LEFT);
			chmodSync(workspaces, 0o000);
			shutFolders.push(workspaces);

			const said = left(workspaces);

			expect(said.lines).toEqual([]);
			expect(said.unread).toEqual([
				`the hyphae's scratch folders: a carry's record can't be read: EACCES, at ${JSON.stringify(workspaces)}`,
			]);
		},
	);

	// Its log may lie in that folder, placed by an arrival back here
	// or written since it left: said gone, a session here is lost.
	it.skipIf(root)(
		"gives no line for a session gone while a folder of pi's sessions can't be listed",
		() => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			const log = logIn(sessions, LEFT);
			done(workspaces, LEFT);
			chmodSync(join(log, ".."), 0o000);
			shutFolders.push(join(log, ".."));

			expect(left(workspaces, sessions)).toEqual({
				lines: [],
				unread: [
					`pi's sessions: ${JSON.stringify(join(log, ".."))} can't be listed`,
					`${SESSION}: its log may lie in a folder of pi's sessions that can't be listed`,
				],
			});
		},
	);

	it.skipIf(root)(
		"says a folder of pi's sessions it can't list, since its sessions get no line",
		() => {
			const workspaces = folder(made, "workspaces");
			const sessions = folder(made, "sessions");
			const log = logIn(sessions, LEFT);
			chmodSync(join(log, ".."), 0o000);
			shutFolders.push(join(log, ".."));

			expect(left(workspaces, sessions)).toEqual({
				lines: [],
				unread: [
					`pi's sessions: ${JSON.stringify(join(log, ".."))} can't be listed`,
				],
			});
		},
	);
});
