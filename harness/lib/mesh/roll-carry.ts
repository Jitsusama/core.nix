/**
 * What the mesh carries across a log's rollover about the person: that
 * they wrote in the log it rolled from, and when they last did.
 *
 * A rolled log holds none of the words typed in the old one, and the
 * presence that said so may be gone by the fresh log's start: a hosted
 * conversation's goes as it ends, and a plain session's a day after.
 * So the mesh says it in the roll's record
 * (extensions/mesh-workflow/peer/runs.ts), and a start reads it there.
 *
 * It decides nothing about turns. A window the person typed in takes
 * its turn for what a peer puts to it, as every cell does: from
 * 9 December 2026 such a window took none, and on 1 January 2027 one
 * that five cells depended on sat on nine questions for nine and a
 * half hours, until its person typed. The person steers a cell by
 * typing in it, and never stands between it and its peers.
 */

import { isRecord } from "../internal/record.ts";
import { rolledFrom } from "../internal/session/rollover.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/** The name the mesh carries its own under when a log rolls over. */
export const MESH_CARRY = "mesh";

/**
 * Whether the person wrote in the log `branch` rolled from, as the
 * mesh said across the roll (the header says why it must). False for
 * a log that never rolled, whose own words say it.
 */
export function drivenBeforeRoll(
	branch: readonly unknown[],
	carry: string = MESH_CARRY,
): boolean {
	const said = rolledFrom(branch)?.carried[carry];
	return isRecord(said) && said.driven === true;
}

/**
 * When the person last wrote in the log `branch` rolled from, as the
 * mesh said across the roll beside `driven`, for the same reason: the
 * presence that said it may be gone by the fresh log's start. Nothing
 * where the roll said no time.
 */
export function spokenBeforeRoll(
	branch: readonly unknown[],
	carry: string = MESH_CARRY,
): number | undefined {
	const said = rolledFrom(branch)?.carried[carry];
	const at = Date.parse(zonedTimeOf(isRecord(said) && said.spoken_at) ?? "");
	return Number.isFinite(at) ? at : undefined;
}
