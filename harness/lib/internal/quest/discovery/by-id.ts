/**
 * The index's two maps, read by a hypha's id under either prefix.
 *
 * A hypha's long id opens with one of two prefixes, and a record
 * renamed from the one to the other keeps its day and its tag. What
 * names it elsewhere is not rewritten with it: a hypha under it still
 * says `parent:` with the id it had, as does a tie, a session's
 * record and a peer's presence, and each is another cell's file to
 * write. So the index answers an id that names no record with the
 * record its twin names, and lists under a hypha those that name it
 * by either id. A record is still listed once, under the id its own
 * README says, and an id that names a record is never answered with
 * its twin's.
 */

import { twinOf } from "../creation/id.ts";
import type { QuestEntry } from "./discovery.ts";

/** Every hypha by id, one named by its twin's id answered too. */
export class HyphaeById extends Map<string, QuestEntry> {
	override get(id: string): QuestEntry | undefined {
		return super.get(id) ?? this.twin(id);
	}

	override has(id: string): boolean {
		return super.has(id) || this.twin(id) !== undefined;
	}

	private twin(id: string): QuestEntry | undefined {
		const twin = twinOf(id);
		return twin === undefined ? undefined : super.get(twin);
	}
}

/**
 * The hyphae under each hypha, by the id each names above it: asked
 * by a hypha's id, those that name it by its twin's follow those that
 * name it by its own.
 */
export class HyphaeUnder extends Map<string, string[]> {
	override get(id: string): string[] | undefined {
		const own = super.get(id);
		const twin = twinOf(id);
		const other = twin === undefined ? undefined : super.get(twin);
		return own && other ? [...own, ...other] : (own ?? other);
	}

	override has(id: string): boolean {
		const twin = twinOf(id);
		return super.has(id) || (twin !== undefined && super.has(twin));
	}
}
