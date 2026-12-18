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
 * That run is a fenced command, which reads the harness's state and
 * can't write it, nor the folder beside the scratches that carries
 * stage in. So this carry stages in its hypha's own scratch, under
 * `tmp/`, which no archive of the scratch packs and no share reads
 * (stage.ts's `stagingWithin`), and writes nowhere else.
 *
 * It packs the one session named, with the trees it holds, and
 * nothing else of its hypha: its other resting sessions, and the
 * trees no session holds, go only with `--hypha`, which the node
 * gives where its own word says the carry is whole. The pack never
 * judges that itself, since what none held stays with the sessions
 * that stay. Whatever else goes, the session's own done file is the
 * last written, since its node's wait ends on it and looks then for
 * the hypha's own.
 *
 * It is refused, with nothing written, where no marker of this boot
 * says the session is parked, where the marker read is another
 * session's, and where the session doesn't rest here: a pi runs it,
 * a host keeps it, or it is none of this hypha's. A park that can't
 * be copied now (parked-along.ts's `ParkStays`) is refused the same.
 * So is one whose hypha's scratch holds more than one archive
 * carries: this pack is handed nothing of its node's order, so it
 * can't send a scratch in parts, and what is past an archive's
 * bounds would stay behind. Its node then wakes it and it carries
 * itself, as before, by an order that says how its scratch goes.
 *
 * Where the session's own carry then doesn't go, what was copied of
 * its park is taken back, so the handover is as it was. The pack
 * removes nothing of the park here: a carry that fails later leaves
 * the session parked as it lay, and `pi-carry settle` retires what
 * is left once the session stands where it went.
 */

import { dirname } from "node:path";
import type { FenceKind } from "../../mesh/presence.ts";
import type { Parked } from "../session/park-marker.ts";
import { doneFileOf, readHandover } from "./handover.ts";
import { messageOf } from "./message.ts";
import {
	type ParkedFrom,
	ParkStays,
	parkedAlong,
	parkTakenBack,
	stagingOfPack,
} from "./parked-along.ts";
import type { QuestHere } from "./quest-here.ts";
import { type CarryingRest, carryRest } from "./rest.ts";
import { handoverMade, stagingWithin } from "./stage.ts";
import { scratchIn } from "./stays-scratch.ts";

/** What packing a parked session needs: a rest's carry, and the park. */
export interface PackingParked extends Omit<CarryingRest, "alongOf"> {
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
}

/** The hypha's scratch a handover lies in: `SCRATCH/handover/MACHINE`. */
const scratchOf = (into: string): string => dirname(dirname(into));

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
	const there = await scratchIn(folder, here.quest, trees);
	if (there === undefined) return undefined;
	if ("unread" in there) return `couldn't be listed (${there.unread})`;
	const { sized } = there;
	if (sized === undefined) return undefined;
	const more = sized.more > 0 ? ` and ${sized.more} more` : "";
	return `holds more than one archive carries (${sized.names.join(", ")}${more})`;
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
 * Packs the parked session into its hypha's handover, its done file
 * last; answers whether all that was asked went. A refusal is said on
 * one `failed` line, having written nothing.
 */
export async function packParked(packing: PackingParked): Promise<boolean> {
	const { session, marker, into, say } = packing;
	const refused = (why: string): false => {
		say({ kind: "failed", why });
		return false;
	};
	if (marker === undefined || marker.session !== session) {
		return refused(
			`${session} isn't parked here by a marker of this boot, so it isn't packed where it lies; its node wakes it to carry itself`,
		);
	}
	if (!packing.here.resting.some((one) => one.id === session)) {
		return refused(
			`${session} doesn't rest here as a session of ${packing.here.quest}: a pi runs it, a host keeps it or nothing of it is recorded, so it isn't packed where it lies`,
		);
	}
	const done = doneFileOf(into, session);
	const written = () => readHandover(done)?.session === session;
	// An ask that came again finds the first's done file and packs nothing.
	const before = written();
	const heavy = before
		? undefined
		: await tooHeavy(scratchOf(into), packing.here, session);
	if (heavy !== undefined) {
		return refused(
			`${session}'s hypha's scratch ${heavy}, and this pack sends a scratch in one archive alone, so it isn't packed where it lies; its node wakes it to carry itself, by an order that says how its scratch goes`,
		);
	}
	let along: ReturnType<typeof parkedAlong> | undefined;
	if (!before) {
		try {
			handoverMade(into);
			along = parkedAlong(marker, packing.from, into);
		} catch (error) {
			parkTakenBack(into, session);
			if (error instanceof ParkStays) return refused(error.message);
			return refused(
				`${session}'s park couldn't be read to go with it: ${messageOf(error)}`,
			);
		}
	}
	const here = packing.hypha
		? packing.here
		: ofSessionAlone(packing.here, session);
	const scratch = scratchOf(into);
	const whole = await stagingWithin(stagingOfPack(into), () =>
		carryRest({
			...packing,
			here,
			// Its node's wait ends on its done file, so the hypha's own is written first.
			last: session,
			alongOf: (one) =>
				one === session && along !== undefined
					? { ...along, scratch, fence: packing.fence }
					: undefined,
		}),
	);
	// No done file names what was copied: nothing of it stays behind.
	if (!before && !written()) parkTakenBack(into, session);
	return whole;
}
