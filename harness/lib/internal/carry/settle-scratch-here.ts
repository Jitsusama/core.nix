/**
 * `pi-carry settle <hypha> --session <id> --landed` on this machine:
 * what the scratch a carried session left here still holds, let go
 * (settle-scratch.ts) by this machine's own records, of who runs
 * here, what stands or holds a file open in it, and where its
 * handover lies, and the code the program ends with. The program
 * asks it through settle-recorded.ts, which writes the session's
 * record after it.
 *
 * The landing's node hands what that machine said home, and this
 * machine's node pipes it in on standard input as one JSON object,
 * `{"on": <the machine landed on>, "arrival": <its word>}`, of at
 * most {@link HANDED_MOST} bytes, then closes it. Neither node
 * judges it: what it proves is asked here alone. Where the landing's
 * node counted, in no fence, what of the scratch's parts stands
 * there (counts-here.ts), it hands that beside the two as
 * `"counted"`, which is the node's own word and not the session's,
 * and lets this machine's own parts go (settle-parts-spent.ts).
 *
 * With `--landed` the scratch alone is asked of: no tree, no folder a
 * session began in and no temporary folder is touched, so a settle
 * of the trees stays the one road to those. It ends 0 where it ran,
 * each line saying what went and what stays and why; 1 where no
 * carry of the session lies here, a `failed` line saying so, or the
 * removal of an entry began and didn't finish, its line saying
 * `kept`; and 64, with nothing looked at, where it was asked wrongly
 * or what was handed is no such object: a terminal hands none, and
 * a pipe not closed within {@link WEIGHED_FOR_MS} is read no longer.
 */

import { existsSync } from "node:fs";
import { type Exec, spawnExec } from "../../core/exec/index.ts";
import { createTreeMemory } from "../../core/work/memory.ts";
import { namesHere } from "../machine/machine.ts";
import { inOwnPidNamespace } from "../process/pid-namespace.ts";
import { isHyphaId } from "../quest/creation/id.ts";
import { sharedScratchFolders } from "../quest/workspace/scratch-elsewhere.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { treeRecordDir } from "../work-records.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import { WEIGHED_FOR_MS } from "./scratch-tagged.ts";
import { holderIn, lsofCwds, type ProcessCwd, processCwds } from "./settle.ts";
import { handoverHere } from "./settle-here.ts";
import { type LeftAsked, type LeftSaid, shedLeft } from "./settle-scratch.ts";
import { isHanded } from "./settle-scratch-rests.ts";
import { openIn, shedsHere } from "./settle-temp.ts";

/**
 * The most bytes that are read: what a landing said, which its node
 * holds to 256 KiB, what its node counted of the scratch's parts,
 * a line of under 256 bytes for each of the 4,096 a carry packs at
 * most, and the machine's name and the object's own words around
 * them.
 */
export const HANDED_MOST = 256 * 1024 + 1024 * 1024 + 1024;

/** A session's id as a done file's name may hold it. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

const HOW =
	"Say whose scratch to let go here, alone, with what its landing said on standard input: pi-carry settle <hypha> --session <id> --landed. Only a settle takes --landed, and never beside --tree.";

const UNREAD = `What was handed on standard input is no JSON object of at most ${HANDED_MOST} bytes naming the machine landed on and its arrival, closed within ${WEIGHED_FOR_MS / 1000} seconds, so nothing was looked at: hand {"on", "arrival"} on a pipe, then close it.`;

/** One asking, as the machine's ways take it. */
interface Asking {
	readonly hypha: string;
	readonly session: string;
	readonly handed: unknown;
	readonly say: (line: LeftSaid) => void;
}

/** How a machine reads what was handed and lets a scratch go. */
export interface LandedWays {
	/**
	 * What standard input holds to its end, or nothing where it holds
	 * more than {@link HANDED_MOST}.
	 */
	readonly read: () => Promise<string | undefined>;
	/**
	 * Lets the scratch go as {@link shedLeft} does; answers whether a
	 * carry of the session lay here, `kept` where a removal of it
	 * began and didn't finish, or why none of that can be told.
	 */
	readonly shed: (
		asking: Asking,
	) => Promise<boolean | "kept" | { untold: string }>;
}

/**
 * What `input` holds to its end, or nothing where it holds more than
 * {@link HANDED_MOST}, is a terminal, which hands nothing and never
 * ends, or isn't closed within `withinMs`: a node that asked is never
 * left waiting on a pipe it forgot to close.
 */
export async function handedOn(
	input: AsyncIterable<Buffer> & { readonly isTTY?: boolean },
	withinMs: number = WEIGHED_FOR_MS,
): Promise<string | undefined> {
	if (input.isTTY === true) return undefined;
	let stop: () => void = () => {};
	const late = new Promise<undefined>((ended) => {
		const clock = setTimeout(ended, withinMs, undefined);
		stop = () => clearTimeout(clock);
	});
	const whole = (async () => {
		const pieces: Buffer[] = [];
		let bytes = 0;
		for await (const piece of input) {
			bytes += piece.length;
			if (bytes > HANDED_MOST) return undefined;
			pieces.push(piece);
		}
		return Buffer.concat(pieces).toString("utf8");
	})();
	try {
		return await Promise.race([whole, late]);
	} finally {
		stop();
	}
}

/**
 * The process with a file open in `folder`, as this machine says it:
 * by /proc where there is one; else by `lsof`, read once an asking,
 * as a Mac has it, and `untold` where that didn't end well or names
 * no open file at all, since this process alone holds several: one
 * stopped part way says some of them, which is no whole list.
 */
export function opensHere(exec: Exec, proc = "/proc"): LeftAsked["openIn"] {
	let files: Promise<ProcessCwd[]> | undefined;
	return async (folder) => {
		if (existsSync(proc)) return openIn(folder, proc);
		files ??= exec("lsof", ["-n", "-Fn"]).then(
			(said) => (said.code === 0 ? lsofCwds(said.stdout) : []),
			() => [],
		);
		const open = await files;
		if (open.length === 0) return "untold";
		return open.find(
			({ cwd }) => cwd === folder || cwd.startsWith(`${folder}/`),
		)?.pid;
	};
}

/**
 * This machine's ways: its standard input, its records and its
 * processes, but the one asking, `self`.
 */
export function waysHere(self: number): LandedWays {
	return {
		read: () => handedOn(process.stdin),
		shed: async ({ hypha, session, handed, say }) => {
			const workspaces = questWorkspacesRoot();
			const found = handoverHere(workspaces, hypha, session, namesHere());
			if ("untold" in found) return found;
			const { from, here } = found;
			// Given a clock, since an `lsof` that waits on a dead mount
			// would hold the asking with no line said.
			const exec = spawnExec({ timeoutMs: WEIGHED_FOR_MS });
			const sheds = shedsHere(workspaces, here);
			let cwds: Promise<ProcessCwd[]> | undefined;
			return shedLeft({
				from,
				here,
				session,
				handed,
				apart: inOwnPidNamespace(),
				seated: sheds.seated,
				away: sheds.away,
				shared: (shared) => sharedScratchFolders(shared),
				holderOf: (folder) =>
					holderIn(folder, {
						brokerHolds: async (held) =>
							(await createTreeMemory(treeRecordDir()).otherHolders(held))
								.length,
						cwds: () => {
							cwds ??= processCwds(exec);
							return cwds;
						},
						self,
					}),
				openIn: opensHere(exec),
				state: sheds.temp.state,
				say,
			});
		},
	};
}

/**
 * Answers `pi-carry settle … --landed` as `positionals` and `values`
 * ask it, saying each line through `say`; answers what to exit with.
 * Whatever is thrown on the way is said as a `failed` line, so a node
 * that asked is never left with none.
 */
export async function landedAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	say: (line: object) => void,
	ways: LandedWays,
): Promise<number> {
	const [word, hypha, ...more] = positionals;
	const { session, ...others } = values;
	const flagged = Object.values(others).some((one) => one !== undefined);
	if (
		word !== "settle" ||
		hypha === undefined ||
		more.length > 0 ||
		flagged ||
		!isHyphaId(hypha) ||
		session === undefined ||
		!SESSION_ID.test(session)
	) {
		say({ kind: "failed", why: HOW });
		return ASKED_WRONGLY;
	}
	let handed: unknown;
	try {
		const text = await ways.read();
		handed = text === undefined ? undefined : JSON.parse(text);
	} catch {
		// Not to be read, or not JSON: refused below as nothing handed.
	}
	if (!isHanded(handed)) {
		say({ kind: "failed", why: UNREAD });
		return ASKED_WRONGLY;
	}
	try {
		const ran = await ways.shed({ hypha, session, handed, say });
		if (ran === true) return 0;
		if (ran === "kept") return 1;
		const why =
			ran === false
				? `This machine holds no done file of session ${session} in hypha ${hypha}'s handover, so no carry of it left a scratch here to let go.`
				: ran.untold;
		say({ kind: "failed", why });
	} catch (error) {
		say({
			kind: "failed",
			why: `The ask stopped before it was done: ${messageOf(error)}`,
		});
	}
	return 1;
}
