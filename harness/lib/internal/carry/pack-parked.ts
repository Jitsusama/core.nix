/**
 * Packing a parked session where it lies, with no pi started: what
 * `pi-carry QUEST --to MACHINE --session ID --parked` does, asked by the
 * session's node as a run in the session's own fence.
 *
 * A session a pi holds parked carries its own work when it is told
 * to, so its node woke it for that: pi's boot, then three seconds
 * before it took the order, then its own exit, 5.5 to 7.5 s of a move
 * that packs in under two (parked-along.ts has the legs). Nothing in
 * the pack needs a pi. The session's log, its trees and its hypha's
 * scratch go as a resting session's do (rest.ts), and beside them
 * what its park keeps, so its done file says it lands parked. A
 * resting session's carry is given no scratch and no fence, since
 * nothing says them for a session no pi runs; this one's are said by
 * its node's run, which lies in the session's own fence, so they go
 * as a pi carrying itself would send them.
 *
 * Two things such a pi sends, this pack doesn't, and no node knows
 * of either. The checkout a session was started in, where no record
 * of the work tool names it, goes with a pi's own carry by its
 * folder (start-taken.ts): a session whose own carry would take one,
 * or that can't be told from one, is refused here, so its node wakes
 * it and nothing it made stays behind unsaid. Its hypha's remembered
 * facts go in a pi's done file into the store of the machine it
 * lands on; gathering them marks the store, which a fenced run can't
 * write, so they don't go. They are read where it lands all the
 * same, from the notes each machine writes beside the hypha's record
 * (shared-notes.ts), as another machine's and not that one's own.
 *
 * It goes whole or not at all, as a pi carrying itself asks: one
 * tree refused and nothing of the session is placed. It packs the one
 * session named, with the trees it holds, and nothing else of its
 * hypha: its other resting sessions, and the trees no session holds,
 * go only with `--hypha`, which the node gives where its own word
 * says the carry is whole, and then they go first, so the session's
 * own done file is the last written and its node's wait ends on it.
 * Without `--hypha` the hypha's own done file of an earlier carry
 * stays as it lies.
 *
 * It is refused, with nothing written, where no marker of this boot
 * says the session is parked, where the marker read is another
 * session's or says no moment it parked, and where the session
 * doesn't rest here: a host keeps it, or it is none of this hypha's.
 * A park that can't be copied now (parked-along.ts's `ParkStays`) is
 * refused the same. So is one whose hypha's scratch holds more than
 * one archive carries: this pack is handed nothing of its node's
 * order, so it can't send a scratch in parts, and what is past an
 * archive's bounds would stay behind. Its node then wakes it and it
 * carries itself, as before, by an order that says how its scratch
 * goes. A hidden name below the scratch's top does go, which a pi's
 * carry sends only where the machine it goes to says it lays one
 * (arrival-takes.ts): a pack is asked only for a machine that says
 * it lands a session parked, and every harness that says that lays
 * them.
 *
 * The fence its run lies in keeps the folder carries stage in,
 * beside the scratches, read-only. So where the system says that
 * folder can't be written, and only there, it stages in its hypha's
 * own scratch, under `tmp/` (stage.ts says why that is safe for a
 * fenced run and for no other), and takes that folder away when it
 * ends with nothing left in it. Run unfenced, it stages where every
 * carry does. That is the agent fence on Linux, which its node lays
 * it in and no other: the fence keeps writable only the scratch its
 * `TMPDIR` names, so its node says `TMPDIR=SCRATCH/tmp` beside where
 * the scratches lie, and a run laid without it can write no handover
 * and is refused. A strict fence and a Mac's refuse a write by other
 * words than a read-only disk's, so a pack laid in one is refused
 * too, and its session takes the wake road; a node packs no session
 * of a strict hold.
 *
 * A done file of the session's name that stands as it begins is
 * believed for nothing, whatever it says: a fenced command of the
 * hypha writes the handover and reads the moment the session parked,
 * so one saying this very park may be nobody's pack. The session is
 * packed over it, as over an earlier carry's, and an ask that comes
 * again packs again, taking what its scratch and its cache carry
 * hold since. The answer is yes only where this park's done file
 * stands at the end.
 *
 * Nothing here says whether a pi began on the session while it was
 * packed: the run lies in a fence, which can't ask after a process
 * outside it. Its node holds the session parked for as long as the
 * pack runs, by the claim on its hold, and that is the only guard.
 * With `--hypha`, a session of the hypha that this run can't ask
 * after stays, and the pack answers that it isn't whole.
 *
 * The pack removes nothing of the park here: a carry that fails
 * later leaves the session parked as it lay, and `pi-carry settle
 * QUEST --retire ID` retires what is left once the session stands
 * where it went.
 */

import { dirname } from "node:path";
import type { FenceKind } from "../../mesh/presence.ts";
import type { Parked } from "../session/park-marker.ts";
import { cutTreeDir } from "../work-records.ts";
import { doneFileOf, readHandover } from "./handover.ts";
import { folderAt } from "./held-once.ts";
import { messageOf } from "./message.ts";
import { sessionBegan } from "./older-files.ts";
import { type ParkedFrom, parkedAlong } from "./parked-along.ts";
import type { QuestHere } from "./quest-here.ts";
import { type CarryingRest, carryRest, type RestLine } from "./rest.ts";
import { stagesBeside, stagingInScratch, stagingWithin } from "./stage.ts";
import { startFolderRead, startReads } from "./start-folder.ts";
import { scratchIn } from "./stays-scratch.ts";

/** What packing a parked session needs: a rest's carry, and the park. */
export interface PackingParked extends Omit<CarryingRest, "packs"> {
	/** The session to pack. */
	readonly session: string;
	/** The hypha's own work goes with it (`--hypha`), as the node's word says the carry is whole. */
	readonly hypha: boolean;
	/** Its marker as this boot's reading gives it; none where it isn't parked. */
	readonly marker: Parked | undefined;
	/** This machine's folders its park is read from. */
	readonly from: ParkedFrom;
	/** The fence this run lies in, which is the session's own. */
	readonly fence: FenceKind;
	/**
	 * The hypha's other sessions this run can't ask after, each left
	 * where it is as one a pi runs; none where it could ask of all.
	 */
	readonly unseen?: readonly string[];
	/** Where the work tool cuts its trees; this machine's unless a test names one. */
	readonly trees?: string;
}

/** The hypha's scratch a handover lies in: `SCRATCH/handover/MACHINE`. */
const scratchOf = (into: string): string => dirname(dirname(into));

/**
 * What the machine a pack goes to lays of a scratch: a hidden name
 * below its top, as every harness that lands a session parked does.
 */
const LAYS = { hiddenGoes: true } as const;

/**
 * Why the scratch at `folder` can't go in the one archive this pack
 * sends, or nothing where it can: what of it would stay for its size,
 * or that it couldn't be listed, which may hide the same.
 */
async function tooHeavy(
	folder: string,
	here: QuestHere,
	session: string,
): Promise<string | undefined> {
	const trees = here.held
		.filter((tree) => tree.sessions.includes(session))
		.map((tree) => tree.path);
	const there = await scratchIn(folder, here.quest, trees, undefined, LAYS);
	if (there === undefined) return undefined;
	if ("unread" in there) return `couldn't be listed (${there.unread})`;
	const { sized } = there;
	if (sized === undefined) return undefined;
	const more = sized.more > 0 ? ` and ${sized.more} more` : "";
	return `holds more than one archive carries (${sized.names.join(", ")}${more})`;
}

/**
 * Why the checkout `marker`'s session was started in keeps it from
 * being packed, or nothing where it doesn't: its own carry would
 * take that checkout by its folder, or what it holds couldn't be
 * told. One a tree among `held` covers goes by its record, and one
 * holding nothing of its own is left by a pi's carry too.
 */
async function startKeeps(
	marker: Parked,
	held: readonly string[],
	places: { readonly home: string; readonly trees: string },
): Promise<string | undefined> {
	const { session, cwd, sessionFile } = marker;
	const real = folderAt(cwd);
	const covers = (tree: string) => {
		const folder = folderAt(tree);
		return real === folder || real.startsWith(`${folder}/`);
	};
	if (held.some(covers)) return undefined;
	// Read as its own carry reads it first (start-taken.ts), which
	// this can't ask: that module starts a shell of pi's, and
	// pi-carry loads none of pi.
	const read = await startFolderRead(startReads(), cwd, {
		...places,
		began: sessionBegan(session, sessionFile),
	});
	if (read.kind === "clean" || read.kind === "apart") return undefined;
	if (read.kind === "brought") {
		return `was started in ${read.folder}, which holds work of its own that no record of the work tool names; its own carry takes that by its folder, and this pack doesn't`;
	}
	if (read.kind === "fenced") {
		// Its own carry reads such a one by git run in a fence it lays; this run lays none.
		return `was started in ${read.folder}, a checkout whose git settings a fenced command can write, so what it holds of its own can't be told without git started in it`;
	}
	return `was started in a checkout that couldn't be told to hold nothing of its own: ${read.why}`;
}

/** `here` as the one session's alone: it, and the trees it holds. */
function ofSessionAlone(here: QuestHere, session: string): QuestHere {
	return {
		...here,
		resting: here.resting.filter((one) => one.id === session),
		hosted: here.hosted.filter((one) => one.id === session),
		sessions: new Set([session]),
		held: here.held.filter((tree) => tree.sessions.includes(session)),
		trees: [],
	};
}

/**
 * Whether the done file at `file` is this pack's own: of `session`
 * and its hypha, saying it lands parked from the park made at
 * `parkedAt`. A fenced command can write a file of that name, and an
 * earlier carry leaves one, so its name alone says nothing.
 */
function isThisParks(
	file: string,
	quest: string,
	session: string,
	parkedAt: string,
): boolean {
	const done: unknown = readHandover(file);
	if (typeof done !== "object" || done === null) return false;
	const said = done as Record<string, unknown>;
	const parked = said.parked as Record<string, unknown> | undefined;
	return (
		said.session === session &&
		said.quest === quest &&
		said.landsParked === true &&
		typeof parked === "object" &&
		parked !== null &&
		parked.parkedAt === parkedAt
	);
}

/** `sessions` as a line names those this run couldn't ask after. */
function unseenSaid(sessions: readonly string[]): string {
	const named =
		sessions.length === 1
			? `session ${sessions[0]} of this hypha stays`
			: `sessions ${sessions.join(", ")} of this hypha stay`;
	return `${named} here: a run in a fence can't ask this machine whether a pi runs one, so the hypha's rest is left for its own carry`;
}

/**
 * Packs the parked session into its hypha's handover, its done file
 * last; answers whether all that was asked went and this park's done
 * file stands. What didn't go is said on one `failed` line; a
 * refusal writes nothing.
 */
export async function packParked(packing: PackingParked): Promise<boolean> {
	const { session, marker, into, hypha } = packing;
	const { quest } = packing.here;
	const refused = (why: string): false => {
		packing.say({ kind: "failed", why });
		return false;
	};
	if (marker === undefined || marker.session !== session) {
		return refused(
			`${session} isn't parked here by a marker of this boot, so it isn't packed where it lies; its node wakes it to carry itself`,
		);
	}
	const { parkedAt } = marker;
	if (typeof parkedAt !== "string" || parkedAt === "") {
		return refused(
			`${session}'s marker says no moment it parked, which is what tells its park from a later one, so it isn't packed where it lies; its node wakes it to carry itself`,
		);
	}
	if (!packing.here.resting.some((one) => one.id === session)) {
		return refused(
			`${session} doesn't rest here as a session of ${quest}: a pi runs it, a host keeps it or nothing of it is recorded, so it isn't packed where it lies`,
		);
	}
	const done = doneFileOf(into, session);
	const packed = () => isThisParks(done, quest, session, parkedAt);
	const scratch = scratchOf(into);
	const held = packing.here.held
		.filter((tree) => tree.sessions.includes(session))
		.map((tree) => tree.path);
	const start = await startKeeps(marker, held, {
		home: packing.home,
		trees: packing.trees ?? cutTreeDir(),
	});
	if (start !== undefined) {
		return refused(
			`${session} ${start}, so it isn't packed where it lies; its node wakes it to carry itself`,
		);
	}
	const heavy = await tooHeavy(scratch, packing.here, session);
	if (heavy !== undefined) {
		return refused(
			`${session}'s hypha's scratch ${heavy}, and this pack sends a scratch in one archive alone, so it isn't packed where it lies; its node wakes it to carry itself, by an order that says how its scratch goes`,
		);
	}
	// One line of why, whatever the carries under it each say.
	const failed: string[] = [];
	const say = (line: RestLine): void => {
		if (line.kind === "failed") failed.push(line.why);
		else packing.say(line);
	};
	const carries = () =>
		carryRest({
			...packing,
			say,
			here: hypha ? packing.here : ofSessionAlone(packing.here, session),
			packs: {
				session,
				alone: !hypha,
				along: {
					...LAYS,
					park: (folder) =>
						parkedAlong(marker, packing.from, folder, packing.largestFile),
					scratch,
					fence: packing.fence,
					whole: true,
				},
			},
		});
	let beside: boolean;
	try {
		beside = stagesBeside(into);
	} catch (error) {
		return refused(
			`${session} isn't packed where it lies, since nowhere to stage its carry could be made: ${messageOf(error)}`,
		);
	}
	const whole = beside
		? await carries()
		: await stagingWithin(stagingInScratch(into), carries);
	const unseen = hypha ? (packing.unseen ?? []) : [];
	if (unseen.length > 0) failed.push(unseenSaid(unseen));
	if (failed.length > 0)
		packing.say({ kind: "failed", why: failed.join("; ") });
	return whole && failed.length === 0 && packed();
}
