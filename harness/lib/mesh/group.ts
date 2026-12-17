/**
 * Groups: the shared spaces every message on the mesh goes to.
 *
 * There are no direct messages. Joel, when the swarm grew inboxes: "i
 * never envisioned dms, that kills coordination and self organization.
 * every message needs to be in a potentially shared space". So a peer
 * is reached through its home group, written as its address with an @
 * (`@5GV2AH`), which it is always a member of and which any other peer
 * may join to follow it. Beside those:
 *
 * - `#machine` (once `#all`, which still names it), the machine's
 *   group, which every peer hears and none joins. It takes only holds
 *   and the answers that end them ({@link machineTakes}): on 25 October
 *   the Karst and walgit sessions heard the mission's progress and
 *   questions there, though none of it was their work.
 * - Named groups a peer joins for its work, such as `#harness`. They
 *   nest as subnets do, and a member of `#harness/gate` also hears
 *   `#harness`, since what concerns the whole concerns each part.
 */

/**
 * The machine's group, which every peer on it hears. Kept as `#all` in
 * what is written, so a peer on an older harness still hears it.
 */
export const ALL = "#all";

/** The machine's group as it is said. */
export const MACHINE = "#machine";

/**
 * How the groups of a hypha's work open, without their #: as they are
 * kept in what is written, which every harness and node reads, and as
 * a session types and reads them. The kept word is what crosses the
 * wire and stands in a presence, so every harness and node routes by
 * one word; the said word is read back as the kept one at the door.
 */
const KEPT_HYPHA = "quest/";
const SAID_HYPHA = "hypha/";

/**
 * A group as a session or the person reads it: a hypha's group, kept
 * as `#quest/x`, is said `#hypha/x`, which `groupNamed` reads back as
 * the kept one. Every other group is said as it is kept.
 */
export function saidGroup(group: string): string {
	const kept = `#${KEPT_HYPHA}`;
	return group.startsWith(kept)
		? `#${SAID_HYPHA}${group.slice(kept.length)}`
		: group;
}

/** Several groups as they are read, in the order given, as one list. */
export function saidGroups(groups: readonly string[]): string {
	return groups.map(saidGroup).join(", ");
}

/**
 * Whether the machine's group takes a message: a hold, or an answer to
 * one, which is how a hold ends for everyone it parked.
 */
export function machineTakes(
	intent: string,
	answers: { readonly intent: string } | undefined,
): boolean {
	return intent === "hold" || answers?.intent === "hold";
}

/**
 * A group as a person or a model types it, made canonical, or nothing
 * when it cannot be one.
 *
 * `machine`, `all` and `global`, with or without a #, are the machine. `#harness` and
 * `harness/x` with a # are named groups, lower-cased, and a hypha's
 * group typed as `#hypha/x` is the `#quest/x` it is kept as. Anything
 * else is a peer's address, upper-cased, with or without its @,
 * standing for that peer's home group.
 */
export function groupNamed(written: string): string | undefined {
	const one = written.trim();
	const typed = one.replace(/^[#@]/, "").toLowerCase();
	if (typed === "machine" || typed === "all" || typed === "global") return ALL;
	const bare = typed.startsWith(SAID_HYPHA)
		? `${KEPT_HYPHA}${typed.slice(SAID_HYPHA.length)}`
		: typed;
	if (one.startsWith("#")) return isPath(bare) ? `#${bare}` : undefined;
	const address = one.replace(/^@/, "").toUpperCase();
	return /^[A-Z0-9]+$/.test(address) ? `@${address}` : undefined;
}

/**
 * Every group in a comma-separated list, canonical and without
 * repeats. What cannot be a group is kept as written, so a sender can
 * be told exactly which part reached nobody.
 */
export function groupsNamed(written: string): string[] {
	const named = written
		.split(",")
		.map((one) => one.trim())
		.filter((one) => one !== "")
		.map((one) => groupNamed(one) ?? one);
	return [...new Set(named)];
}

/**
 * What `to` says with the word `orchestrator` left out, and whether it
 * was there. Until 16 December the word was read as the address of the
 * session a mark on a quest above the sender's named, so a session
 * took its questions to a cell above it without knowing which. No
 * session answers to one above it, so the word names nobody: it is
 * left out, however it is written, and the sender is told what to name
 * in its place. A `to` that never names it comes back as written.
 */
export function orchestratorLeftOut(written: string): {
	readonly to: string;
	readonly named: boolean;
} {
	const parts = written.split(",").map((one) => one.trim());
	const word = (one: string) =>
		one.replace(/^[#@]/, "").toLowerCase() === ORCHESTRATOR;
	if (!parts.some(word)) return { to: written, named: false };
	const to = parts.filter((one) => one !== "" && !word(one)).join(", ");
	return { to, named: true };
}

/** The word in `to` that once named a cell above the sender. */
const ORCHESTRATOR = "orchestrator";

/** The word in `to` that names whoever carries what needs the person. */
const PERSON = "person";

/**
 * What `to` says once the word `person` in it is read as the address of
 * the person's steward. With no steward the word is left out and
 * `missing` says so, for the sender to tell the person in its reply:
 * until 16 December it was then read as `orchestrator`, so what needed
 * the person went to whichever cell sat above the sender. Only the
 * bare word, as with `need`, so a group called `#person` and a quest
 * whose address is PERSON are still reached as themselves.
 */
export function personNamed(
	written: string,
	stewardedBy: string | undefined,
): { readonly to: string; readonly missing: boolean } {
	const parts = written.split(",").map((one) => one.trim());
	if (!parts.some(isPerson)) return { to: written, missing: false };
	const to = [
		...new Set(
			parts.flatMap((one) =>
				isPerson(one) ? (stewardedBy ? [stewardedBy] : []) : [one],
			),
		),
	]
		.filter((one) => one !== "")
		.join(", ");
	return { to, missing: stewardedBy === undefined };
}

/**
 * What `to` says with the word `person` left out, for the person's own
 * steward, who tells the person in its reply rather than through
 * anyone; nothing when the word is all it names. A `to` that never
 * names the word comes back as written, so an empty one still routes
 * by rule or back to the asker.
 */
export function personLeftOut(written: string): string | undefined {
	const parts = written.split(",").map((one) => one.trim());
	if (!parts.some(isPerson)) return written;
	const rest = parts.filter((one) => one !== "" && !isPerson(one));
	return rest.length > 0 ? rest.join(", ") : undefined;
}

/** Whether one part of `to` is the bare word `person`. */
function isPerson(one: string): boolean {
	return one.toLowerCase() === PERSON;
}

/** The word in `to` that asks for whichever cell works on a need. */
export const NEED = "need";

/**
 * What `to` says with the word `need` taken out, and whether it was
 * there: the cell it names is found by what the need is about
 * (lib/mesh/need-route.ts), so a session asks for help without knowing
 * which session that is, and without asking a leader to know. Only the
 * bare word is read so, in any case, so a group called `#need` is still
 * reached as one.
 */
export function needNamed(written: string): {
	readonly to: string;
	readonly asked: boolean;
} {
	const parts = written.split(",").map((one) => one.trim());
	const word = (one: string) => one.toLowerCase() === NEED;
	if (!parts.some(word)) return { to: written, asked: false };
	const to = parts.filter((one) => one !== "" && !word(one)).join(", ");
	return { to, asked: true };
}

/** The home group of a peer going by this address. */
export function homeOf(address: string): string {
	return `@${address}`;
}

/** What a repository's group is named after (scope.ts names each). */
export const REPOSITORY_GROUP = "#repo/";

/**
 * Whether a group is a repository's: the one a peer is in for having
 * a tree of the repository, as every peer working there is, rather
 * than one it joined or a hypha's.
 */
export function isRepositoryGroup(group: string): boolean {
	return group.startsWith(REPOSITORY_GROUP);
}

/**
 * The longest group a presence may name: a quest's group twelve deep,
 * where the deepest on the Mac on 23 November was five (41 long).
 * A presence naming a longer one has it dropped where it is read, so a
 * group past it is never joined, rather than joined and heard by none.
 */
export const MOST_GROUP_CHARS = 96;

/**
 * Whether a canonical group is one a peer joins rather than is born in,
 * and no longer than `MOST_GROUP_CHARS`.
 */
export function isJoinable(group: string): boolean {
	return (
		group !== ALL &&
		(group.startsWith("#") || group.startsWith("@")) &&
		group.length <= MOST_GROUP_CHARS
	);
}

/**
 * Whether a peer that is a member of these groups hears a message sent
 * to this one: when it is a member, or a member of one of its parts.
 */
export function hears(groups: readonly string[], group: string): boolean {
	return (
		group === ALL ||
		groups.some((own) => own === group || own.startsWith(`${group}/`))
	);
}

/** Segments of letters, digits and dashes, joined by /. */
function isPath(name: string): boolean {
	return name
		.split("/")
		.every((segment) => /^[a-z0-9][a-z0-9-]*$/.test(segment));
}
