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
 * A reader matches a record by its fields and parses no key, and reads
 * past a field it doesn't know. No node, a node that knows no such
 * kind and no record all read as nothing said, which holds a review
 * for the person wherever only their say would let it go (mycelium's
 * protocol, Biddings and Arrangements).
 *
 * A say that holds a post back is not lost to silence, though. A node
 * that lists no biddings, by not answering in time or by knowing no
 * such kind, is not heard ({@link BiddingHeard}), and neither is one
 * whose record for the change doesn't read whole: either may hide a
 * decline, so nothing they arranged lets a post go then. A record
 * for an author and repository that doesn't read whole likewise ends
 * what an older one arranged.
 */

import { isRecord } from "../internal/record.ts";
import { listAt, nodeSocket } from "./node.ts";
import { standsApart } from "./stands-apart.ts";
import { workerSocket } from "./worker-socket.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/** How long a node gets to list what the person bid or arranged. */
export const BIDDINGS_PATIENCE_MS = 2000;

/** The word a node names its one person by. */
const PERSON = "person";

/** What the person bids of a post on one change. */
export type BidMode = "post" | "show" | "decline";

/** The most letters of a change a node keeps a bidding on. */
const CHANGE_MOST = 300;

/** The mark of a showing, as a node keeps one: sixty-four hex letters. */
const SHOWING = /^[0-9a-f]{64}$/;

/**
 * What a press on one choice of a row asks the person's node to keep:
 * a bidding on `change`, saying `mode`. The row's maker writes it and
 * the person's surface asks it of the node at their press; a session
 * can ask no bidding itself.
 */
export interface ChoiceBid {
	/** The change, spelled as the posting gate looks a bidding up by. */
	readonly change: string;
	readonly mode: "post" | "decline";
	/**
	 * The mark of what the row shows (lib/core/review/posting/shown.ts),
	 * so the bidding says which showing the press was made on.
	 */
	readonly showing?: string;
}

/**
 * The bid a choice read from outside carries, whole or not at all: an
 * object of exactly a change a node would keep, a mode a press may
 * bid and, where it says one, the mark of a showing, as a node
 * carries one across a link.
 */
export function choiceBidFrom(value: unknown): ChoiceBid | undefined {
	if (!isRecord(value)) return undefined;
	const { change, mode, showing, ...more } = value;
	if (Object.keys(more).length > 0) return undefined;
	if ("showing" in value && !isShowingMark(showing)) return undefined;
	if (typeof change !== "string" || change === "") return undefined;
	// A node refuses a change past its bound or with a blank at an end.
	if ([...change].length > CHANGE_MOST || change.trim() !== change) {
		return undefined;
	}
	if (mode !== "post" && mode !== "decline") return undefined;
	return { change, mode, ...(isShowingMark(showing) ? { showing } : {}) };
}

/** Whether `value` is the mark of a showing, as a node would keep it. */
function isShowingMark(value: unknown): value is string {
	return typeof value === "string" && SHOWING.test(value);
}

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
	/** The mark of the showing their press was made on, where it said one. */
	readonly showing?: string;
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
	/**
	 * The number the host gives the author's account, where it gives
	 * one: an arrangement for every repository is then read by this
	 * alone, since a login can pass to another account.
	 */
	readonly account?: string;
	/**
	 * Whether the change's host numbers its accounts, whether or not
	 * this change says its author's: one that says none there reads no
	 * arrangement for every repository at all.
	 */
	readonly numbered?: boolean;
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

/**
 * An instant a record holds as RFC 3339, in milliseconds, or nothing:
 * a time with no zone is none, since two machines would read it as
 * different instants.
 */
function instant(value: unknown): number | undefined {
	const zoned = zonedTimeOf(value);
	return zoned === undefined ? undefined : Date.parse(zoned);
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
	const { showing } = record;
	if (record.person !== PERSON) return undefined;
	// A mark that isn't one can't say which showing was pressed on.
	if (showing !== undefined && !isShowingMark(showing)) return undefined;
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
	return {
		change,
		mode,
		by,
		surface,
		at,
		...(showing === undefined ? {} : { showing }),
	};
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

/**
 * Whether a node's list of its `bidding` kind holds a record for
 * `change` that doesn't read whole: what they bid there can't be
 * told, and may hold a post back.
 */
export function biddingUnread(line: string, change: string): boolean {
	return (recordsOf(line) ?? []).some(
		(record) => record.change === change && biddingIn(record) === undefined,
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
 * What an arrangement's `repository` says where it is for every
 * repository of its host, and what made the only kind that may say
 * so: the machine's own list, which a node keeps as the person's.
 * A press arranges one repository, and a node refuses one that
 * says otherwise.
 */
const EVERY_REPOSITORY = "*";
const DECLARED = "declared";

/**
 * What opens an arrangement's `author` where it names an account by
 * the number its host gives it. No login holds a colon.
 */
const ACCOUNT = "id:";

/**
 * The arrangement a node's list of its `arrangement` kind holds for
 * `of`'s author and repository, its three names matched in any ASCII
 * case, while it stands; nothing where the newest one for them is
 * ended, or one for them doesn't read whole, which may be its ending.
 *
 * Where the node keeps none for that repository, the one its list
 * declared for every repository of the host is read the same way.
 * One kept for the repository, standing or ended, is the narrower
 * say and decides alone, so a press still ends one repository.
 *
 * Where the host numbers its accounts and the change says its
 * author's (`of.account`), the one for every repository is read only
 * where its author is that number, said as `id:` and the number,
 * which no login can spell: a login grants nothing there, since
 * another account can take one given up. A change of such a host
 * that says no number (`of.numbered` alone) reads none.
 */
export function arrangementFrom(
	line: string,
	of: Arranged,
): Arrangement | undefined {
	const named = (value: unknown, name: string) =>
		typeof value === "string" && sameName(value, name);
	const numbered = (value: unknown) =>
		of.account !== undefined && value === `${ACCOUNT}${of.account}`;
	const byNumber = of.account !== undefined || of.numbered === true;
	const hosted = (recordsOf(line) ?? []).filter((record) =>
		named(record.host, of.host),
	);
	const one = hosted.filter(
		(record) =>
			named(record.repository, of.repository) &&
			(named(record.author, of.author) || numbered(record.author)),
	);
	if (one.length > 0) return standingOf(one);
	const every = standingOf(
		hosted.filter(
			(record) =>
				record.repository === EVERY_REPOSITORY &&
				(byNumber ? numbered(record.author) : named(record.author, of.author)),
		),
	);
	return every?.by === DECLARED && every.paths.length === 0 ? every : undefined;
}

/**
 * The newest of `theirs`, the records kept by one key, while it
 * stands; nothing where it is ended or one of them doesn't read
 * whole.
 */
function standingOf(
	theirs: readonly Record<string, unknown>[],
): Arrangement | undefined {
	const read = theirs.flatMap((record) => arrangementIn(record) ?? []);
	if (read.length < theirs.length) return undefined;
	const newest = read.reduce<ReturnType<typeof arrangementIn>>(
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
 * The sockets asked for what the person bid, in order. A session
 * whose commands run `fenced` asks the worker socket alone, whose
 * folder its commands can't write, so none of them can listen in the
 * node's place and say an arrangement. One that runs unfenced is
 * refused there, and asks the machine's node's own socket after it:
 * that lies in the account's own folder, which such a session's
 * commands can write as they can its log, so what is listed there
 * may hold a post back and never lets one go ({@link biddingAt}).
 */
export function biddingSockets(
	fenced: boolean,
	env: NodeJS.ProcessEnv = process.env,
): readonly string[] {
	return [workerSocket(env), fenced ? undefined : nodeSocket(env)].flatMap(
		(one) => one ?? [],
	);
}

/** What a node said when asked for a kind: its line, and who could have said it. */
export interface Said {
	/** The node's answer, one line. */
	readonly line: string;
	/** Whether a command of this account could listen there in the node's place. */
	readonly replaceable: boolean;
}

/**
 * The first of `sockets` whose node lists `kind`, as its answer line,
 * and whether a command of this account could listen there in the
 * node's place. A node that answers and lists nothing when asked for
 * `fields` is asked once more for `older`, where given: the fields a
 * node from before the newest of them knows.
 */
async function listed(
	sockets: readonly string[],
	kind: string,
	fields: readonly string[],
	patience: number,
	older?: readonly string[],
): Promise<Said | undefined> {
	for (const socket of sockets) {
		const line = await listAt(socket, kind, fields, patience);
		if (line === undefined) continue;
		if (recordsOf(line) !== undefined) {
			return { line, replaceable: !standsApart(socket) };
		}
		if (older === undefined) continue;
		const again = await listAt(socket, kind, older, patience);
		if (again !== undefined && recordsOf(again) !== undefined) {
			return { line: again, replaceable: !standsApart(socket) };
		}
	}
	return undefined;
}

/** The fields of a bidding every node that keeps one knows. */
const BIDDING_FIELDS = ["change", "person", "mode", "by", "surface", "at"];

/** Those, and the mark of a showing, which a node since it keeps. */
const BIDDING_FIELDS_MARKED = [...BIDDING_FIELDS, "showing"];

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

/** What a node said when asked what the person bid on a change. */
export type BiddingHeard =
	| {
			/** A node listed its biddings, and each for the change read whole. */
			readonly heard: true;
			/** What they bid on the change, where they bid anything. */
			readonly bidding?: Bidding;
			/**
			 * The node listens where a command of this account could in
			 * its place, so a post it lists is left out and no press to
			 * post is read here.
			 */
			readonly replaceable?: true;
	  }
	| {
			/** No node listed them, or one for the change didn't read whole. */
			readonly heard: false;
	  };

/**
 * What the person bid on `change`, as the first of `sockets` whose node
 * lists biddings holds it; not heard where none lists them, or a
 * record of that node's for the change doesn't read whole. A post
 * listed where a command of this account could listen in the node's
 * place is read as nothing bid: a session nobody is behind could
 * have said it. What holds a post back is read from either.
 */
export async function biddingAt(
	sockets: readonly string[],
	change: string,
	patience: number = BIDDINGS_PATIENCE_MS,
): Promise<BiddingHeard> {
	return biddingHeardIn(await saidAt("bidding", sockets, patience), change);
}

/**
 * What a node lists of the person's biddings or arrangements, as the
 * first of `sockets` that lists the kind says it.
 */
export function saidAt(
	kind: "bidding" | "arrangement",
	sockets: readonly string[],
	patience: number = BIDDINGS_PATIENCE_MS,
): Promise<Said | undefined> {
	return kind === "bidding"
		? listed(sockets, kind, BIDDING_FIELDS_MARKED, patience, BIDDING_FIELDS)
		: listed(sockets, kind, ARRANGEMENT_FIELDS, patience);
}

/** What the person bid on `change`, as a node's `listing` of biddings holds it. */
export function biddingHeardIn(
	listing: Said | undefined,
	change: string,
): BiddingHeard {
	if (listing === undefined || biddingUnread(listing.line, change)) {
		return { heard: false };
	}
	const { replaceable } = listing;
	const said = biddingFrom(listing.line, change);
	const bidding = replaceable && said?.mode === "post" ? undefined : said;
	return {
		heard: true,
		...(bidding === undefined ? {} : { bidding }),
		...(replaceable ? { replaceable } : {}),
	};
}

/**
 * What the person arranged for `of`'s author and repository, as the
 * first of `sockets` whose node lists arrangements holds it while it
 * stands; nothing where none does or it holds none, and nothing for
 * one that posts where a command of this account could listen in
 * the node's place.
 */
export async function arrangementAt(
	sockets: readonly string[],
	of: Arranged,
	patience: number = BIDDINGS_PATIENCE_MS,
): Promise<Arrangement | undefined> {
	return arrangementSaidIn(await saidAt("arrangement", sockets, patience), of);
}

/** What the person arranged for `of`, as a node's `listing` of arrangements holds it. */
export function arrangementSaidIn(
	listing: Said | undefined,
	of: Arranged,
): Arrangement | undefined {
	if (listing === undefined) return undefined;
	const arrangement = arrangementFrom(listing.line, of);
	return listing.replaceable && arrangement?.mode === "post"
		? undefined
		: arrangement;
}
