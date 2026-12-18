/**
 * Words a steer brings that ask no turn: `"no_turn": true` beside
 * words with no act.
 *
 * A steer's words are a talk: idle they start a turn, and a parked
 * session is woken for them. Some words only tell a session a thing
 * it should know with what it does next, as the launcher telling it
 * that the person put its ask off, and a turn of its own for them is
 * a wake, and dollars, on a cell at rest. A steer that says no turn
 * is handed over with none, read by the session's next model call as
 * a mesh fyi is, and wakes no parked peer
 * (extensions/mesh-workflow/peer/no-turn.ts, parked.ts).
 *
 * Such words are the machine's, whomever the file claims: nobody
 * waits on a turn they don't ask, so they are never a line of the
 * person's. Saying it only takes away, so it is believed of any
 * writer. Only words say it, and only as true: beside an act it says
 * nothing, and the act is taken as it was.
 *
 * Known and kept: a harness from before the field reads the words
 * alone, as a talk, so they start a turn there and wake a parked
 * session; and a node that passes on only the fields it knows drops
 * it, so the words then ask a turn as any steer's do.
 */

/**
 * Whether a steer's file, as `parsed`, says its words ask no turn:
 * `"no_turn": true` and no act.
 */
export function saysNoTurn(parsed: object): boolean {
	return !("act" in parsed) && "no_turn" in parsed && parsed.no_turn === true;
}
