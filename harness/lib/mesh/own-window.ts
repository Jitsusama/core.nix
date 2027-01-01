/**
 * The old home of what the mesh carries across a log's rollover, kept
 * only so the one file still importing from it needn't move. That file
 * (lib/internal/session/person-behind.ts) decides when a session acts in
 * the person's name, and a change to it waits on a reader outside the
 * fence; the rule this file was named for is gone (roll-carry.ts says
 * why). Import from roll-carry.ts; this goes once that import moves.
 */

export { drivenBeforeRoll } from "./roll-carry.ts";
