/**
 * The fence a pi begins in on a cloud room, and what a spawn does so
 * that one never stays looser than it was declared.
 *
 * A room's launcher starts each session at the fence its node began
 * the hold in, whatever the session's own words say, so a pi handed
 * strict is asked of the room's node as strict. A room once started no
 * session strict: handed strict it ended the session as it began, after
 * its start had answered as started, so two starts ended unseen
 * (WCJQSG [db847c30]), or it started the session at fence, and every
 * strict pi was refused here before its node was asked. A room now
 * starts one strict (VBFIQ7 [a5ad8226]), and which rooms do is read
 * from what each says of itself, never from a list kept here:
 *
 * - Before anything is shared or started, the room's own declaration
 *   is read from the node (lib/mesh/strict-start.ts). A room that
 *   declares no launcher for its strict fence, or that no agent's
 *   session starts in it, is asked for nothing, and so is one whose
 *   declaration can't be read.
 * - Once started, the fence its node says the hold began in is read
 *   from the start's answer. A hold that began in any other, or in one
 *   the node didn't say, is ended, and the answer says so.
 * - A start that drew no answer to read names no hold, so it is never
 *   said as started, and its refusal says its fence is unread.
 *
 * Which machine is a room is read as it was: by a cloud need, or by
 * the room names the asking machine's config tells. A room it knows
 * by neither, named as the machine, is read here as none.
 *
 * Not seen: a room whose node says the hold began strict and whose
 * launcher then ends the session as it begins. Nothing runs looser
 * there, but the start answers as started. Both systems the rooms
 * ran on as this was written take strict (9R6RA6 [b2f4acfc]). And a
 * hold that began looser runs, told its first words, until its end
 * lands: the read back comes after the start.
 *
 * A fence is a claim about the work that only its spawner can make
 * (ISXEG8's tests), so nothing is declared for a spawn that is
 * refused: each refusal names the fence it may declare and the
 * person's own machine, which starts what a room can't.
 */

import { shellQuote } from "../../../lib/core/internal/terminal/drivers/shared.ts";
import {
	FENCE_TESTS,
	type FenceDeclaration,
} from "../../../lib/internal/fence/fence-declaration.ts";
import {
	type SettledWorkplace,
	whyUntold,
} from "../../../lib/internal/workplace/workplace.ts";
import { type NodeStarted, nodeSocket } from "../../../lib/mesh/node.ts";
import {
	endHeldAt,
	type HoldEnded,
	type StrictDeclared,
	strictDeclaredAt,
} from "../../../lib/mesh/strict-start.ts";

/** What of a spawn its start on a room is judged by. */
export interface RoomStart {
	/** The room, as its node names it. */
	readonly machine: string;
	/** The command the session runs. */
	readonly command: string;
	/** Where this harness works, which names the person's own machine. */
	readonly workplace?: SettledWorkplace;
}

/**
 * The person's own machine as a line sends work to it: how the line
 * says it, how a spawn names it, and, where the line has no name for
 * it, a sentence saying why. Told a name, the line says it. Told
 * nothing, it says the machine's role and leaves the name to whoever
 * spawns, so the way through stays open and no sentence names an empty
 * machine, and says the config names none, so whoever reads it knows a
 * setting would. Told wrongly, it says the same role and which way the
 * config failed, in the reader's fixed words, rather than reading as a
 * machine told nothing.
 */
export function ownMachine(asked: Pick<RoomStart, "workplace">): {
	readonly said: string;
	readonly naming: string;
	readonly unread: string;
} {
	const place = asked.workplace ?? {};
	const own = place.ownMachine;
	const why = whyUntold(place);
	return {
		said: own ?? "a machine of the person's own",
		naming: `name ${own ?? "that machine"} as ${own === undefined ? "the spawn's" : "its"} machine, with no cloud need`,
		unread:
			why === undefined
				? ""
				: ` Which machine that is isn't told here: ${why}.`,
	};
}

/**
 * Why a pi whose words a room's launcher can't take word for word is
 * refused: it would be held and never start (spawn-held.ts,
 * `roomPiWords`).
 */
export function wordsRefused(asked: RoomStart): string {
	const own = ownMachine(asked);
	return `Nothing was started: ${asked.machine} is a cloud room, which starts a session only for pi named bare with plain words, told word for word. Any other command it runs as its worker inside the fence, where the room's pi can't start, though the start still answers as started. This command isn't that: ${asked.command}. Spawn it as pi with options a shell reads as themselves, its first words given as the spawn's note, or start it on ${own.said}: ${own.naming}.${own.unread}`;
}

/** What a room's node is asked of a strict start, before it and after. */
export interface StrictRoom {
	/** What `machine` declares of its strict fence. */
	readonly declared: (machine: string) => Promise<StrictDeclared>;
	/** Ends the hold a start began, by the id its holder keeps it by. */
	readonly end: (held: string) => Promise<HoldEnded>;
}

/** The machine's node, asked both. */
export const strictByNode: StrictRoom = {
	declared: (machine) => strictDeclaredAt(nodeSocket(), machine),
	end: (held) => endHeldAt(nodeSocket(), held),
};

/**
 * How every refusal of a strict start on a room ends: the two ways on
 * a session can take, the fence it may declare where both tests hold
 * and the person's own machine where either fails.
 */
function waysOn(asked: RoomStart): string {
	const own = ownMachine(asked);
	return `This one would start strict: it was declared so, or nothing was declared and its spawner is strict. Declare fence: "fence" on the spawn, or on its hypha with need-add. ${FENCE_TESTS} Work that fails either test starts on ${own.said}: ${own.naming}.${own.unread}`;
}

/**
 * Why a pi that would start strict on the room `asked.machine` is
 * asked of nobody, or nothing where the room declares that it starts
 * a session strict.
 */
export async function strictRefused(
	asked: RoomStart,
	room: StrictRoom,
): Promise<string | undefined> {
	const declared = await room.declared(asked.machine);
	if (declared.kind === "starts") return undefined;
	const opens =
		declared.kind === "starts none"
			? `${asked.machine} starts no session strict: ${declared.why}. Nothing was started or shared.`
			: `${asked.machine} can't be known to start a session strict: ${declared.why}. Nothing was started or shared, since a session never starts looser than it was declared.`;
	return `${opens} ${waysOn(asked)}`;
}

/**
 * The fence a room's node is told for a pi handed strict: strict, as
 * it was declared, or as nobody's word where the spawn claimed less
 * for it, which a strict spawner's child does (spawn-stage.ts). The
 * room starts the session at the fence its node is told, so told less
 * it would start looser than it was handed.
 */
export function toldStrict(
	claimed: FenceDeclaration | undefined,
): FenceDeclaration {
	return claimed?.kind === "strict"
		? claimed
		: { kind: "strict", from: "default" };
}

/** What a plan of a strict start on a room says of its read back. */
export function strictPlanned(machine: string): string {
	return ` Its hold is ended again unless ${machine}'s node says it began in the strict fence.`;
}

/** A strict start a room's node refused, said machine first, then its ways on. */
export function strictUnstarted(
	asked: RoomStart,
	reason: string,
	unshared: string,
): string {
	return `${asked.machine}'s node started nothing strict: ${reason}.${unshared} ${waysOn(asked)}`;
}

/**
 * A strict start that drew no answer this harness can read, said
 * machine first. Its hold, where one began, is named by nobody, so its
 * fence can't be read back and nothing can be ended from here: the
 * refusal says so, and how its fence is read after all. `onLog` is
 * the session a resumed one would run as, which is never asked again.
 */
export function strictUnread(
	asked: RoomStart,
	reason: string,
	onLog: string | undefined,
	unshared: string,
): string {
	const again =
		onLog === undefined
			? "Spawn it again within ten minutes: it is asked under the same name, which a node that knows start names answers with that start, and its fence is then read back and its hold ended where that isn't strict."
			: `Look for it there, as session ${onLog}, and end its hold where it runs (mycelium holds HELD end): spawned again from this session within ten minutes it is refused rather than asked again, since a second start could put two pis on its log.`;
	return `${asked.machine}'s start of this session drew no answer to read: ${reason}. So the fence its hold began in can't be read back, and no hold is named to end: one that began there after all isn't known to run strict. ${again}${unshared} ${waysOn(asked)}`;
}

/** What reading back a strict start came to. */
export type BeganStrict =
	| { readonly ok: true; readonly said: string }
	| { readonly ok: false; readonly refusal: string };

/**
 * Reads back the fence `started` began in, as its node said it, for a
 * pi that was to start strict: said as it began where that is strict,
 * and otherwise its hold is ended through `room` and the refusal says
 * what it began in and what came of the end.
 */
export async function beganStrict(
	asked: RoomStart,
	started: NodeStarted,
	room: StrictRoom,
): Promise<BeganStrict> {
	const { machine, held, fence } = started;
	if (fence === "strict") {
		return {
			ok: true,
			said: ` ${machine}'s node says its hold began in the strict fence.`,
		};
	}
	const began =
		fence === undefined
			? "in a fence its node didn't say, as a node from before that word leaves it"
			: fence === "none"
				? "in no fence"
				: "in the agent fence";
	const ended = await room.end(held);
	const came = ended.ok
		? `so its hold ${held} was ended and no session of it runs there`
		: `and its hold ${held} couldn't be ended (${ended.reason}), so it runs there until it is ended: mycelium holds ${shellQuote(held)} end`;
	return {
		ok: false,
		refusal: `${machine} began this session's hold ${began}, not strict as it was declared, ${came}. ${waysOn(asked)}`,
	};
}
