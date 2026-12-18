/**
 * The call that starts a cell from a room, said where a spawn's own
 * roads end.
 *
 * `quest spawn` asks a pi host or the realm's node, and a room has
 * neither: its sessions reach their node through the worker's socket
 * alone (worker-socket.ts). On 11 December a session on a room was
 * refused by both, each refusal true and neither naming the call that
 * works there, so it ran a fleet of subagents for work Joel wanted in
 * cells: "that sort of idiocy should not be possible".
 *
 * The road is said only where a new session was to start. A refusal
 * that takes up a session already there (a resume, or the repeat of a
 * spawn that went unanswered and may have opened one) stands alone: a
 * cell started beside it would be a second. The call it names takes
 * the machine the spawn asked for, where that was another, and it
 * says what the cell is not held to, since a sprout carries none of
 * the fence, sandbox or needs a spawn was asked with. Its words name
 * no hypha for the cell to extend: until 18 December 2026 they named
 * the one the work was for, which a cell on another machine is
 * refused, the record not being there, and which put a second
 * session at a tip where it was. It takes the piece's title in their
 * place and germinates a ramus for the cell itself, which its node
 * gives to the machine the cell lands on (sprout-ramus.ts).
 */

import { workerSocket } from "./worker-socket.ts";

/** How the road opens, up to the call it names. */
const OPENS =
	"This machine is a room: it runs no pi host, and hypha inoculate doesn't ask a room's node. From a room, start a cell with mesh_sprout";

/** What the road says of the cell that call starts. */
const ENDS =
	"its title naming the piece and its words saying the work: it germinates a ramus of that title under the hypha this session extends, or names a live one of that title there, and the cell extends that ramus; given no title, the cell makes a hypha of its own. Either is held to no fence, sandbox or needs asked of this spawn. A subagent fleet is never run in a cell's place.";

/** A machine's name as a sentence may carry it. */
export const MACHINE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/** What a spawn that starts a new session was asked for, as the road reads it. */
export interface RoadFor {
	/** Whether it takes up a session already there, which starts no cell. */
	readonly takesUp?: boolean;
	/** The machine it named, where that is another than this one. */
	readonly machine?: string;
}

/**
 * The call that starts a cell from this machine where it is a room,
 * else nothing: with the `machine` the spawn asked for where it named
 * another, and with none where it named none or this one. A name no
 * sentence may carry is left out, as if none was named.
 */
export function startFromARoom(
	env: Readonly<Record<string, string | undefined>> = process.env,
	machine?: string,
): string | undefined {
	if (workerSocket(env) === undefined) return undefined;
	return machine !== undefined && MACHINE.test(machine)
		? `${OPENS}, its machine ${machine}, ${ENDS}`
		: `${OPENS} and no machine, ${ENDS}`;
}

/**
 * `refusal` ending with {@link startFromARoom}'s call where this
 * machine is a room and the spawn was to start a new session.
 */
export function withRoomsRoad(
	refusal: string,
	env: Readonly<Record<string, string | undefined>> = process.env,
	spawn: RoadFor = {},
): string {
	if (spawn.takesUp) return refusal;
	const road = startFromARoom(env, spawn.machine);
	return road === undefined ? refusal : `${refusal} ${road}`;
}
