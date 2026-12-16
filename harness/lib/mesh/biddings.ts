/**
 * What the person bids of a post in their name, as their machines' nodes
 * keep it: a bidding on one change (post, show it first, or decline) and
 * an arrangement with one author for one repository (post, or show
 * first), read from the node's `bidding` and `arrangement` kinds.
 *
 * Only a surface the node proves writes either, at a press of the
 * person's, and a session can ask for neither: what is read here is
 * their own say, and nothing a session or a peer said. The node of the
 * machine they pressed at tells each bidding to the machines it made, so
 * a session on one of those reads at its own node what they pressed at
 * their desk.
 *
 * A reader matches a record by its fields and parses no key, reads past
 * a field it doesn't know, and takes a record that doesn't read whole as
 * none. No node, a node that knows no such kind and no record all read
 * as nothing said, which holds a review for the person wherever only
 * their say would let it go (mycelium's protocol, Biddings and
 * Arrangements).
 */

import { isRecord } from "../internal/record.ts";
import { listAt, nodeSocket } from "./node.ts";
import { workerSocket } from "./worker-socket.ts";

/** How long a node gets to list what the person bid or arranged. */
export const BIDDINGS_PATIENCE_MS = 2000;

/** The word a node names its one person by. */
const PERSON = "person";

/** What the person bids of a post on one change. */
export type BidMode = "post" | "show" | "decline";

/** How much each mode holds back, the least first, as the node orders them. */
const HOLDS_BACK: Record<BidMode, number> = { post: 0, show: 1, decline: 2 };

/** What the person bid of a post in their name on one change. */
export interface Bidding {
	/** The change, by its page, or its label where its host gives none. */
	readonly change: string;
	readonly mode: BidMode;
	/** What made it, in its surface's own word, such as `press`. */
	readonly by: string;
	/** Which of the person's surfaces it was made at, as a node proved. */
	readonly surface: string;
	/** When they bid it, in milliseconds since 1970. */
	readonly at: number;
}

/** What the person arranged with one author for one repository, while it stands. */
export interface Arrangement {
	readonly host: string;
	readonly author: string;
	readonly repository: string;
	/** The paths it is narrowed to; none for the whole repository. */
	readonly paths: readonly string[];
	readonly mode: "post" | "show";
	readonly by: string;
	readonly surface: string;
	/** When they arranged it, in milliseconds since 1970. */
	readonly at: number;
}

/** Whose requests in which repository an arrangement is looked for. */
export interface Arranged {
	readonly host: string;
	readonly author: string;
	readonly repository: string;
}

/** The records a node's list answers with, or nothing where it lists none. */
function recordsOf(
	line: string | undefined,
): Record<string, unknown>[] | undefined {
	if (line === undefined) return undefined;
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		// Not a list this reader knows: the node said nothing.
		return undefined;
	}
	if (!isRecord(answer) || !Array.isArray(answer.records)) return undefined;
	return answer.records.filter(isRecord);
}

/** A word a record holds, or nothing where it holds none. */
function word(value: unknown): string | undefined {
	return typeof value === "string" && value !== "" ? value : undefined;
}

/** An instant a record holds as RFC 3339, in milliseconds, or nothing. */
function instant(value: unknown): number | undefined {
	const at = typeof value === "string" ? Date.parse(value) : Number.NaN;
	return Number.isFinite(at) ? at : undefined;
}

/** Whether two names a host gave are one, folding ASCII case as a node does. */
function sameName(one: string, other: string): boolean {
	return one.toLowerCase() === other.toLowerCase();
}

/** The bidding a record holds, where it reads whole and is the person's. */
function biddingIn(record: Record<string, unknown>): Bidding | undefined {
	const { mode } = record;
	const [change, by, surface] = [record.change, record.by, record.surface].map(
		word,
	);
	const at = instant(record.at);
	if (record.person !== PERSON) return undefined;
	if (mode !== "post" && mode !== "show" && mode !== "decline") {
		return undefined;
	}
	if (
		change === undefined ||
		by === undefined ||
		surface === undefined ||
		at === undefined
	) {
		return undefined;
	}
	return { change, mode, by, surface, at };
}

/**
 * Of two biddings for one change, the one that stands, as a node orders
 * them: the later, and of two bid at one instant the one that holds
 * more back.
 */
function standing(one: Bidding, other: Bidding): Bidding {
	if (one.at !== other.at) return one.at > other.at ? one : other;
	return HOLDS_BACK[one.mode] >= HOLDS_BACK[other.mode] ? one : other;
}

/**
 * The bidding a node's list of its `bidding` kind holds for `change`,
 * matched letter for letter as it was bid; nothing where it holds none
 * that reads whole.
 */
export function biddingFrom(line: string, change: string): Bidding | undefined {
	return (recordsOf(line) ?? [])
		.flatMap((record) => biddingIn(record) ?? [])
		.filter((one) => one.change === change)
		.reduce<Bidding | undefined>(
			(held, one) => (held === undefined ? one : standing(held, one)),
			undefined,
		);
}

/** The arrangement a record holds, ended or not, where it reads whole and is the person's. */
function arrangementIn(
	record: Record<string, unknown>,
): (Arrangement & { readonly stands: boolean }) | undefined {
	const { mode, state, paths } = record;
	const [host, author, repository, by, surface] = [
		record.host,
		record.author,
		record.repository,
		record.by,
		record.surface,
	].map(word);
	const at = instant(record.at);
	if (record.person !== PERSON) return undefined;
	if (mode !== "post" && mode !== "show") return undefined;
	if (state !== "stands" && state !== "ended") return undefined;
	if (!Array.isArray(paths) || paths.some((path) => word(path) === undefined)) {
		return undefined;
	}
	if (
		host === undefined ||
		author === undefined ||
		repository === undefined ||
		by === undefined ||
		surface === undefined ||
		at === undefined
	) {
		return undefined;
	}
	return {
		host,
		author,
		repository,
		paths: paths.map(String),
		mode,
		by,
		surface,
		at,
		stands: state === "stands",
	};
}

/**
 * The arrangement a node's list of its `arrangement` kind holds for
 * `of`'s author and repository, its three names matched in any ASCII
 * case, while it stands; nothing where the newest one for them is
 * ended, or none reads whole.
 */
export function arrangementFrom(
	line: string,
	of: Arranged,
): Arrangement | undefined {
	const newest = (recordsOf(line) ?? [])
		.flatMap((record) => arrangementIn(record) ?? [])
		.filter(
			(one) =>
				sameName(one.host, of.host) &&
				sameName(one.author, of.author) &&
				sameName(one.repository, of.repository),
		)
		.reduce<ReturnType<typeof arrangementIn>>(
			// Of two made at one instant the ended one stands.
			(held, one) =>
				held === undefined ||
				one.at > held.at ||
				(one.at === held.at && !one.stands)
					? one
					: held,
			undefined,
		);
	if (newest === undefined || !newest.stands) return undefined;
	const { stands: _stands, ...arrangement } = newest;
	return arrangement;
}

/**
 * The sockets asked for what the person bid, in order: a worker
 * machine's socket for its sessions, then the machine's node's own.
 */
export function biddingSockets(
	env: NodeJS.ProcessEnv = process.env,
): readonly string[] {
	return [workerSocket(env), nodeSocket(env)].flatMap((one) => one ?? []);
}

/** The first of `sockets` whose node lists `kind`, as its answer line. */
async function listed(
	sockets: readonly string[],
	kind: string,
	fields: readonly string[],
	patience: number,
): Promise<string | undefined> {
	for (const socket of sockets) {
		const line = await listAt(socket, kind, fields, patience);
		if (recordsOf(line) !== undefined) return line;
	}
	return undefined;
}

/** The fields of a bidding a reader asks its node for. */
const BIDDING_FIELDS = ["change", "person", "mode", "by", "surface", "at"];

/** The fields of an arrangement a reader asks its node for. */
const ARRANGEMENT_FIELDS = [
	"person",
	"host",
	"author",
	"repository",
	"paths",
	"mode",
	"state",
	"by",
	"surface",
	"at",
];

/**
 * What the person bid on `change`, as the first of `sockets` whose node
 * lists biddings holds it; nothing where none does or it holds none.
 */
export async function biddingAt(
	sockets: readonly string[],
	change: string,
	patience: number = BIDDINGS_PATIENCE_MS,
): Promise<Bidding | undefined> {
	const line = await listed(sockets, "bidding", BIDDING_FIELDS, patience);
	return line === undefined ? undefined : biddingFrom(line, change);
}

/**
 * What the person arranged for `of`'s author and repository, as the
 * first of `sockets` whose node lists arrangements holds it while it
 * stands; nothing where none does or it holds none.
 */
export async function arrangementAt(
	sockets: readonly string[],
	of: Arranged,
	patience: number = BIDDINGS_PATIENCE_MS,
): Promise<Arrangement | undefined> {
	const line = await listed(
		sockets,
		"arrangement",
		ARRANGEMENT_FIELDS,
		patience,
	);
	return line === undefined ? undefined : arrangementFrom(line, of);
}
