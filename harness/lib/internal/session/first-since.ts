/**
 * When an ask first stood, read from what a want says of it.
 *
 * An ask the person's words ended and its session asks again is raised
 * anew, and says beside its new start when it first stood, so it can
 * still be ordered and aged by how long it has waited in all
 * (`WantEvent.firstSince`, wants.ts). Whatever reads that from outside,
 * a presence or a want kept on disk, reads it here by one rule.
 */

/**
 * When an ask first stood, as a want says it: `first` as an ISO time
 * where it reads as a time earlier than `since`, and nothing where it
 * doesn't, so a reader never takes a later or unreadable one for an
 * age.
 */
export function firstSinceOf(
	first: unknown,
	since: string,
): string | undefined {
	if (typeof first !== "string") return undefined;
	const at = Date.parse(first);
	return Number.isFinite(at) && at < Date.parse(since)
		? new Date(at).toISOString()
		: undefined;
}
