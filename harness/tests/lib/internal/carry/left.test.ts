/**
 * Whether each session a machine holds left it by a carry, as a judge
 * of that machine's stop is answered (lib/internal/carry/left.ts):
 * the answers `pi-carry left`'s own tests don't reach, which need a
 * clock held still, a record that says a carry failed, or a scratch
 * that can't be read.
 */

import { chmodSync, mkdirSync, utimesSync, writeFileSync } from "node:fs";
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

	// A quest's own carry writes a done file named for the quest, and
	// stages under the quest's id: neither is a session's.
	it("reads a quest's own done file and staged carry as no session's", () => {
		const workspaces = folder(made, "workspaces");
		const into = join(workspaces, QUEST, "handover", HERE);
		writtenAt(join(into, `${QUEST}.done.json`), LEFT);
		writtenAt(
			join(workspaces, ".carrying", QUEST, "carrying-one", ".carry.json"),
			LEFT,
			JSON.stringify({
				into,
				owner: QUEST,
				machine: HERE,
				pid: 1,
				placed: [],
			}),
		);

		expect(left(workspaces)).toEqual({ lines: [], unread: [] });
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

	describe("beside a quest's scratch that can't be read", () => {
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
			// Made now, long after the leaving these cases are set at.
			logIn(sessions, LEFT + 5 * 60_000);
			done(workspaces, LEFT);
			shut(workspaces, OTHER);

			const said = left(workspaces, sessions, SESSION);

			expect(said.lines).toEqual([]);
			expect(said.unread).toEqual([
				`${SESSION}: its log here was placed since it left, and a quest's scratch that can't be read may hold its arrival back`,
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

	it("answers nothing where the quests' scratch folders can't be listed", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		chmodSync(workspaces, 0o000);
		shutFolders.push(workspaces);

		const said = left(workspaces);

		expect(said.lines).toEqual([]);
		expect(said.unread).toEqual([
			`the quests' scratch folders: a carry's record can't be read: EACCES, at ${JSON.stringify(workspaces)}`,
		]);
	});

	it("says a folder of pi's sessions it can't list, since its sessions get no line", () => {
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
	});
});
