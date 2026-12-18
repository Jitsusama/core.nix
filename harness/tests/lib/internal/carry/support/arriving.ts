/**
 * A session carried from one machine and arrived on another, through
 * real git, for the tests of arriving: what the leaving machine puts in
 * its handover, and the arrival that takes it up.
 */

import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect, vi } from "vitest";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import {
	type ArrivalLine,
	type Arriving,
	arrive,
	type Clock,
} from "../../../../../lib/internal/carry/arrive.ts";
import { arrivingHere } from "../../../../../lib/internal/carry/arriving-here.ts";
import {
	type Carrying,
	carryAway,
} from "../../../../../lib/internal/carry/carry-away.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../../lib/internal/carry/handover.ts";
import type { CarriedNote } from "../../../../../lib/internal/carry/notes.ts";
import type { Timed } from "../../../../../lib/internal/carry/timings.ts";
import { sessionFolderOf } from "../../../../../lib/internal/quest/reopening/carried.ts";
import { treesHeldByNow } from "../../../../../lib/internal/work-records.ts";
import { sessionAddress } from "../../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../../lib/mesh/steer.ts";
import { git } from "../../../../support/git-fixture.ts";
import { bareOrigin, cloneAt, commit, exec, folder } from "./machines.ts";

/** The quest every carried session here belongs to. */
export const QUEST = "QEST-20261107-CARRY1";

/** The session carried. */
export const SESSION = "01a19111-arrive";

/**
 * Carries the session from `home`, where it holds `tree`, into `into`:
 * what a machine writes of a session's leaving, its done file with it.
 */
export async function leavesFrom(
	made: string[],
	home: string,
	tree: string,
	into: string,
): Promise<void> {
	const file = join(folder(made, "sessions"), `2026-11-07_${SESSION}.jsonl`);
	writeFileSync(
		file,
		`${JSON.stringify({ type: "session", id: SESSION, cwd: tree })}\n`,
	);
	await carryAway({
		exec,
		into,
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: tree, file },
		trees: [tree],
	});
}

/** A clock that moves only as it is slept on, calling `at` each time. */
export function fakeClock(at: (now: number) => void = () => {}): Clock {
	let now = 0;
	return {
		now: () => now,
		sleep: async (ms) => {
			now += ms;
			at(now);
		},
	};
}

/**
 * Holds `names` back from the handover at `from`, as a slow share
 * holds a file still crossing; answers what lands one beside its
 * done file.
 */
export function heldBack(from: string, names: readonly string[]) {
	const away = (name: string) => join(from, "..", name);
	for (const name of names) renameSync(join(from, name), away(name));
	return (name: string) => renameSync(away(name), join(from, name));
}

/**
 * What a machine that is no room hands an arrival of the session, what
 * it warned, and the steers that wait on the session, read once each.
 */
export function handedHere(made: string[], steers = folder(made, "steer")) {
	const warned: string[] = [];
	const handed = arrivingHere({
		session: SESSION,
		quest: folder(made, "hypha"),
		registry: folder(made, "registry"),
		steers,
		records: folder(made, "records"),
		room: undefined,
		say: () => {},
		warn: (line) => warned.push(line),
	});
	const told = () =>
		takeSteers(inboxOf(steers, sessionAddress(SESSION)), "1").steers.map(
			({ text }) => text,
		);
	return { handed, warned, told };
}

/**
 * An exec that keeps each git fetch's or clone's arguments and the seconds it was
 * bounded to, read from the clock its call was given just before it, or
 * none where it had none. The clock is read through a spy on
 * `AbortSignal.timeout`, which a test's `vi.restoreAllMocks` ends.
 * A fetch fed its refs through sh, as origin-view's `fed` runs one, is
 * kept too, with sh's arguments, which end in git's own.
 */
export function boundedFetches(): {
	through: Exec;
	fetches: { args: string[]; seconds?: number }[];
} {
	let bound: number | undefined;
	const timeout = AbortSignal.timeout.bind(AbortSignal);
	vi.spyOn(AbortSignal, "timeout").mockImplementation((ms) => {
		bound = ms / 1000;
		return timeout(ms);
	});
	const fetches: { args: string[]; seconds?: number }[] = [];
	const through: Exec = (command, args) => {
		if (
			(command === "git" || (command === "sh" && runsGit(args))) &&
			(args.includes("fetch") || args.includes("clone"))
		) {
			fetches.push(bound === undefined ? { args } : { args, seconds: bound });
		}
		bound = undefined;
		return exec(command, args);
	};
	return { through, fetches };
}

/** Whether sh's `args` run a script that runs git. */
function runsGit(args: readonly string[]): boolean {
	return args[0] === "-c" && /\bgit\b/.test(args[1] ?? "");
}

/** The quest's scratch the handover folder `from` lies in. */
export function scratchOf(from: string): string {
	return dirname(dirname(from));
}

/** The `cwd` the session file placed for `cwd` in `store` names. */
export function placedCwd(store: string, cwd: string): string {
	const placed = join(
		sessionFolderOf(store, cwd),
		`2026-11-07_${SESSION}.jsonl`,
	);
	return JSON.parse(readFileSync(placed, "utf8").split("\n")[0] ?? "").cwd;
}

/** Carrying and arriving, each folder made kept in `made` for removal. */
export function arrivals(made: string[]) {
	/**
	 * The leaving machine's session, carried: a tree at `~/src/app` on a
	 * branch with a commit no remote has, a change, a file never added
	 * and a session file, put in a handover folder. The session ran in
	 * the tree, or in the folder `ranIn` names under the leaving home.
	 * A case that names its own handover folder carries into one an
	 * earlier carry here left.
	 */
	async function carried(
		ranIn?: string,
		moved: Pick<
			Carrying,
			| "fence"
			| "notes"
			| "largestFile"
			| "above"
			| "scratch"
			| "parts"
			| "gzipped"
			| "ahead"
			| "rolls"
		> & { readonly into?: string } = {},
		shaped: (tree: string) => Promise<void> = async () => {},
	) {
		const origin = await bareOrigin(made);
		const leaving = folder(made, "leaving");
		const tree = await cloneAt(origin, join(leaving, "src", "app"));
		await git(tree, "checkout", "-q", "-b", "topic");
		await shaped(tree);
		const head = await commit(tree, "work.txt", "unpushed\n");
		writeFileSync(join(tree, "README.md"), "changed, never committed\n");
		writeFileSync(join(tree, "draft.txt"), "never added\n");
		const cwd = ranIn === undefined ? tree : join(leaving, ranIn);
		mkdirSync(cwd, { recursive: true });
		const sessionFile = join(
			folder(made, "sessions"),
			`2026-11-07_${SESSION}.jsonl`,
		);
		writeFileSync(
			sessionFile,
			`${JSON.stringify({ type: "session", id: SESSION, cwd })}\n${'{"type":"message"}\n'.repeat(500)}`,
		);
		const from =
			moved.into ?? join(folder(made, "scratch"), QUEST, "handover", "kestrel");
		await carryAway({
			exec,
			into: from,
			home: leaving,
			quest: QUEST,
			session: { id: SESSION, cwd, file: sessionFile },
			trees: [tree],
			...moved,
		});
		return { origin, from, head };
	}

	/**
	 * A session carried from a tree whose commits on `branches` were
	 * pushed to origin after a twin was cloned beside the arriving tree at
	 * `home`, so it needs each from origin. A branch but `topic` is cut
	 * from it and merged back into it. Answers the commit each was pushed
	 * at, too.
	 */
	async function needingOrigin(
		home: string,
		branches: readonly string[] = ["topic"],
	) {
		const pushed: Record<string, string> = {};
		const sent = await carried(undefined, {}, async (tree) => {
			const url = await git(tree, "remote", "get-url", "origin");
			await cloneAt(url, join(home, "src", "twin"));
			for (const branch of branches) {
				await git(tree, "checkout", "-q", "-B", branch, "topic");
				pushed[branch] = await commit(tree, `${branch}.txt`, "pushed\n");
				await git(tree, "push", "-q", "origin", branch);
				await git(tree, "checkout", "-q", "topic");
			}
			const cut = branches.filter((branch) => branch !== "topic");
			if (cut.length > 0) await git(tree, "merge", "-q", "--no-edit", ...cut);
		});
		return { ...sent, pushed };
	}

	/**
	 * Arrives on a machine whose home is `home`, keeping every line said
	 * and how long each step took, running its commands through `through`,
	 * with the unzip limit, stop signal, session store, asking after
	 * its pi or place its trees are made in that `given` names.
	 */
	async function arriveAt(
		home: string,
		from: string,
		clock: Clock = fakeClock(),
		taken: CarriedNote[][] = [],
		given: Partial<
			Pick<
				Arriving,
				| "largestUnzipped"
				| "signal"
				| "sessions"
				| "inUse"
				| "aboveInto"
				| "kept"
				| "wantsInto"
				| "wantsLeft"
				| "looksInto"
				| "waitingInto"
				| "turns"
				| "scratchLaid"
				| "partsTaken"
				| "parentCame"
				| "treesLeft"
				| "fenceFor"
				| "trees"
				| "records"
			>
		> = {},
		through: Exec = exec,
	) {
		const said: ArrivalLine[] = [];
		const timings: Timed[] = [];
		const store = given.sessions ?? folder(made, "store");
		const whole = await arrive({
			takeNotes: async (quest, notes) => {
				expect(quest, "notes are taken up for the carried quest").toBe(QUEST);
				taken.push([...notes]);
				return notes.length;
			},
			exec: through,
			from,
			session: SESSION,
			home,
			scratch: scratchOf(from),
			clock,
			say: (line) => said.push(line),
			timed: (timed) => {
				timings.push(timed);
			},
			// Known to be written and started by nothing here, unless told.
			inUse: () => undefined,
			...given,
			sessions: store,
		});
		return { whole, said, store, timings };
	}

	/**
	 * Carries the session on from `home`, where it ran in `cwd`, with the
	 * trees the records in `records` say it holds; answers each tree its
	 * done file names, by where it lies and the commit it stood at.
	 */
	async function carriedOn(home: string, records: string, cwd: string) {
		const into = join(folder(made, "onward"), QUEST, "handover", "arrived");
		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: SESSION, cwd },
			trees: await treesHeldByNow(SESSION, records),
		});
		const handover = readHandover(doneFileOf(into, SESSION));
		return {
			trees: handover?.trees.map((tree) => [tree.path, tree.head]),
			cwd: handover?.cwd,
		};
	}

	return { carried, needingOrigin, arriveAt, carriedOn };
}
