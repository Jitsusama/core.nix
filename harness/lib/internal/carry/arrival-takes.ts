/**
 * What a machine's pi-carry says its arrival takes, in one line, and
 * how a machine a session would leave reads that line. A leaving
 * machine can't see a room: a room laid with a pi-carry from before
 * its arrival made a tree in the trees its sessions share
 * (arrival-place.ts) refuses such a tree on arrival, once the session
 * has ended where it ran, so it arrives without the tree or starts
 * nowhere. So a room says what its pi-carry takes: whoever lays one
 * there writes the line `pi-carry takes` prints into the room's
 * declaration, the room's node copies it into the order of each carry
 * bound there (the steer's `takes`, lib/mesh/steer-who.ts), and the
 * session judges its own trees by it while it still runs
 * (room-takes.ts).
 *
 * The line is JSON: `takes`, the number 1, the shape this reader
 * knows; `sharedTrees`, whether an arrival here makes a tree in a
 * room's shared trees, which it does only on a room's disk, said
 * under `roomTrees` too, its older key, which is all that a harness
 * from before the newer one and the program that empties a machine
 * read; and `wants`, that an arrival here lays again what the
 * session it brings had standing to its person, a question or a
 * block (arrived-wants.ts). That key is there for whatever picks a
 * machine for a session with one standing, since a pi-carry older
 * than the key says none; nothing in this package reads it. And
 * `scratchParts`, that an arrival here lays a scratch that came in
 * parts (scratch-parts-laid.ts): it is this harness's word of what
 * it lays and never of a road, so a node passes it on unread, and a
 * machine a session leaves packs parts only where its node says of
 * its own road that it reaches here as well
 * ({@link scratchPartsSaid}, scratch-parts-packed.ts). A pi-carry
 * older than the key says none, and lays one archive. And
 * `scratchPartsAwaited`, that an arrival here starts its session
 * ahead of such parts and lays them once they have landed
 * (scratch-late-parts.ts), as a node sends them: a pi-carry that
 * says `scratchParts` alone reads its parts as it comes on, and
 * would call ones still on their way missing. And `sessionParent`,
 * that an arrival here starts its session on a rolled log and lays
 * the whole log that follows it (parent-laid.ts): a machine a
 * session leaves rolls its log only for one that says so
 * ({@link sessionParentSaid}), since a pi-carry older than the key
 * would place the rolled log and leave the whole one where it
 * landed, read by nothing. And `scratchHiddenNames`, that an
 * arrival here lays a hidden name below a scratch's top
 * (scratch-goes.ts):
 * a pi-carry older than the key ends its laying at the first, so a
 * machine a session leaves packs one only for a machine that says
 * so ({@link scratchHiddenNamesSaid}). And `scratchGzipped`, that
 * an arrival here unzips a scratch's archive that crossed gzipped
 * (scratch-gzipped.ts): a pi-carry older than the key reads that
 * file's name as no archive's and says nothing of a scratch, so a
 * machine a session leaves gzips one only for a machine that says
 * so ({@link scratchGzippedSaid}). It is this pi-carry's word and
 * not that of the pi that starts the session: one started on an
 * older harness awaits no gzipped archive that lands after its
 * session came, which then waits for a newer pi or an asking of
 * `pi-carry lays`. And `scratchAhead`, that an
 * arrival here places a scratch sent ahead of its carry
 * (scratch-ahead-placed.ts): a pi-carry older than the key would
 * lay what changed since the last pass as if it were the scratch
 * whole, so a carry brings only that for a machine that says so
 * ({@link scratchAheadSaid}). And `packsParked`, which is of the
 * machine a session leaves and no arrival's: that this pi-carry
 * packs a parked session where it lies (pack-parked.ts) and retires
 * the park it leaves (park-retired.ts). Nothing here reads it; a
 * node does, to ask those words of no pi-carry that would refuse
 * them as asked wrongly. And `landsParked`, that an arrival
 * here asked `--parked` lands a session that left at rest parked,
 * with no pi started (parked-lands.ts): a pi-carry older than the key
 * refuses that flag, so a node offers a parked landing only to a
 * machine that says so, and wakes a resting session to carry it
 * anywhere else ({@link landsParkedSaid}). Whatever else the
 * line holds is passed over, so a later pi-carry may say more. A
 * reader vouches for nothing it can't read: a word of another
 * number, one that is no such line, one longer than any pi-carry
 * prints and one whose two keys for such a tree disagree
 * are none that says such a tree is made. They are told apart from
 * the word a node writes for a room that declared none
 * ({@link UNSAID}), and from an empty line, since what mends them
 * lies with whatever wrote the word and not in the room's
 * declaration.
 *
 * The line is the room's own claim, checked against nothing. Whatever
 * can write a room's declaration, or a session's inbox, can write any
 * word, as it can write the order itself: a false yes sends a carry on
 * as it went before any word was asked for, and a false no keeps a
 * session running where it is.
 */

import type { RoomLayout } from "../room/layout.ts";
import { type RoomDisk, roomShared } from "../room/place.ts";

/** What stands for a room that declared nothing of its pi-carry. */
export const UNSAID = "unsaid";

/** What an order keeps for a word that came and couldn't be kept. */
export const UNREAD = "unread";

/** Longer than any line a pi-carry prints, so no word of one. */
const MOST = 400;

/** What a room's word says of a tree in the trees its sessions share. */
export type RoomTreesSaid = "made" | "not made" | "unsaid" | "unread";

/**
 * The line `pi-carry takes` prints on the machine whose disk is
 * `disk`, this one's by default: what this pi-carry's arrival takes
 * there.
 */
export function takesSaid(
	disk?: Pick<RoomDisk, "isFolder">,
	layout?: RoomLayout,
): string {
	const made = roomShared(disk, layout) !== undefined;
	// The older key goes once no harness that leaves a machine, and
	// nothing that empties one, reads it alone.
	return JSON.stringify({
		takes: 1,
		roomTrees: made,
		sharedTrees: made,
		wants: true,
		scratchParts: true,
		scratchPartsAwaited: true,
		sessionParent: true,
		scratchHiddenNames: true,
		scratchGzipped: true,
		scratchAhead: true,
		packsParked: true,
		landsParked: true,
	});
}

/**
 * Whether `line` says an arrival makes a tree in the trees a room's
 * sessions share: by its newer key, `sharedTrees`, or its older,
 * `roomTrees`, whichever it holds. Nothing where it holds neither,
 * one that is no boolean, or two that disagree.
 */
function madeIn(line: object): boolean | undefined {
	const said = ["sharedTrees", "roomTrees"]
		.filter((key) => key in line)
		.map((key) => (line as Record<string, unknown>)[key]);
	const [first] = said;
	if (typeof first !== "boolean") return undefined;
	return said.every((one) => one === first) ? first : undefined;
}

/**
 * A steer's `takes` as an order keeps it: the room's word as it was
 * written, or {@link UNREAD} where what came is no string or runs
 * past any line a pi-carry prints. The node asked and something
 * answered, so it never reads as a node that wrote no word.
 */
export function takesKept(takes: unknown): string {
	return typeof takes === "string" && takes.length <= MOST ? takes : UNREAD;
}

/**
 * What `said`, a room's word as an order holds it, says of a tree
 * bound for the room's shared trees: made, not made, nothing, as a
 * room that declared none says and an empty line does, or a word
 * this reader can't read and so vouches for nothing by. The word for
 * none is read past the space around it, as the line is: a word
 * copied out of a file comes with the file's line end.
 */
export function roomTreesSaid(said: string): RoomTreesSaid {
	const word = said.trim();
	if (word === UNSAID || word === "") return "unsaid";
	const line = lineIn(said);
	if (line === undefined) return "unread";
	const made = madeIn(line);
	if (made === undefined) return "unread";
	return made ? "made" : "not made";
}

/**
 * Whether `said`, a room's word as an order holds it, says its
 * arrival lays a scratch that came in parts: only a line this reader
 * reads that says so in as many words. No word, the word for none,
 * one unread and a line from before the key all say it doesn't.
 */
export function scratchPartsSaid(said: string | undefined): boolean {
	return saysYes(said, "scratchParts");
}

/**
 * Whether `said`, a room's word as an order holds it, says its
 * arrival starts its session ahead of a scratch's parts and lays
 * them once they have landed, as a node sends them: read as
 * {@link scratchPartsSaid} reads its word, and no more vouched for.
 */
export function scratchPartsAwaitedSaid(said: string | undefined): boolean {
	return saysYes(said, "scratchPartsAwaited");
}

/**
 * Whether `said`, a room's word as an order holds it, says its
 * arrival starts a session on a rolled log and lays the whole log
 * that follows it: read as {@link scratchPartsSaid} reads its word,
 * and no more vouched for.
 */
export function sessionParentSaid(said: string | undefined): boolean {
	return saysYes(said, "sessionParent");
}

/**
 * Whether `said`, a room's word as an order holds it, says its
 * arrival lays a hidden name below a scratch's top: read as
 * {@link scratchPartsSaid} reads its word, and no more vouched for.
 */
export function scratchHiddenNamesSaid(said: string | undefined): boolean {
	return saysYes(said, "scratchHiddenNames");
}

/**
 * Whether `said`, a room's word as an order holds it, says its
 * arrival unzips a scratch's archive that crossed gzipped: read as
 * {@link scratchPartsSaid} reads its word, and no more vouched for.
 */
export function scratchGzippedSaid(said: string | undefined): boolean {
	return saysYes(said, "scratchGzipped");
}

/**
 * Whether `said`, a room's word as an order holds it, says its
 * arrival places a scratch sent ahead of its carry: read as
 * {@link scratchPartsSaid} reads its word, and no more vouched for.
 */
export function scratchAheadSaid(said: string | undefined): boolean {
	return saysYes(said, "scratchAhead");
}

/**
 * Whether `said`, a room's word as an order holds it, says an arrival
 * there asked `--parked` lands a session at rest parked: read as
 * {@link scratchPartsSaid} reads its word, and no more vouched for.
 * For a leaving side that says its session left at rest only to a
 * machine that parks it.
 */
export function landsParkedSaid(said: string | undefined): boolean {
	return saysYes(said, "landsParked");
}

/** Whether `said` is a line this reader reads whose `key` is true. */
function saysYes(said: string | undefined, key: string): boolean {
	const line = said === undefined ? undefined : lineIn(said);
	return (
		line !== undefined &&
		(line as Readonly<Record<string, unknown>>)[key] === true
	);
}

/** `said` as a line of the shape this reader knows, or nothing. */
function lineIn(said: string): object | undefined {
	if (said.length > MOST) return undefined;
	let line: unknown;
	try {
		line = JSON.parse(said);
	} catch {
		// No JSON is no line, as the word for one an order couldn't keep.
		return undefined;
	}
	if (typeof line !== "object" || line === null) return undefined;
	return "takes" in line && line.takes === 1 ? line : undefined;
}
