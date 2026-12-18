/**
 * Quest and document ID minting.
 *
 * IDs are deterministic in shape, random in suffix:
 *
 *     PREFIX-YYYYMMDD-XXXXXX
 *
 * `PREFIX` is one of the four-character codes for a hypha
 * or a kind of document. `YYYYMMDD` is the creation date in the
 * local timezone (we never coordinate IDs across timezones,
 * so local is what the user expects to see). `XXXXXX` is a
 * six-character base-36 (upper) random suffix giving roughly
 * 2.18 billion distinct IDs per kind per day.
 */

import { randomBytes } from "node:crypto";

/**
 * The kind of document each prefix names. A kind has two: the one every
 * document made so far carries, which is still the one minted (`PLAN`,
 * `RSCH`, `BRIF`, `RPRT`), and the mycelium's word for it, read
 * beside it so that every machine reads an id of the new shape before
 * any machine mints one. A plan is a rhizomorph, the cord a mycelium
 * lays toward what it grows to (`RHIZ`); research a haustorium, the
 * organ that draws from a host (`HAUS`); a brief an inoculum, what is
 * laid to start growth elsewhere (`INOC`); a report a spore print,
 * the record a fruiting body leaves (`PRNT`).
 */
const DOCUMENT_PREFIX_KIND = {
	PLAN: "plan",
	RHIZ: "plan",
	RSCH: "research",
	HAUS: "research",
	BRIF: "brief",
	INOC: "brief",
	RPRT: "report",
	PRNT: "report",
} as const;

/** The prefixes a document's id opens with, under both of each kind's. */
export const DOCUMENT_PREFIXES = Object.keys(
	DOCUMENT_PREFIX_KIND,
) as (keyof typeof DOCUMENT_PREFIX_KIND)[];

/** Every prefix an id opens with: a hypha's two, then the documents'. */
export const ID_PREFIXES = ["QEST", "HYPH", ...DOCUMENT_PREFIXES] as const;
export type IdPrefix = (typeof ID_PREFIXES)[number];

/**
 * The prefixes a hypha's long id opens with. `QEST` is the one every
 * record made while a hypha was called a quest carries, and the one
 * still minted; `HYPH` is read beside it, so that every machine reads an
 * id of the new shape before any machine mints one.
 */
const HYPHA_PREFIXES: readonly string[] = ["QEST", "HYPH"];

// YYYY: 1900-2999. MM: 01-12. DD: 01-31. This is a
// shape check, not a perfect calendar validator: it
// rejects the obvious garbage (00000000, 20261345) the
// old `\d{8}` accepted while staying cheap.
const DATE_PATTERN =
	"(?:19|2[0-9])\\d{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12]\\d|3[01])";
const ID_REGEX = new RegExp(
	`^(${ID_PREFIXES.join("|")})-(${DATE_PATTERN})-([0-9A-Z]{6})$`,
);
const ID_REGEX_BODY = `(${ID_PREFIXES.join("|")})-(${DATE_PATTERN})-([0-9A-Z]{6})`;

/**
 * The pattern a whole id matches, as `isId` tests it, for code that
 * runs where it can't import this module, such as a thread's program.
 */
export const ID_PATTERN = ID_REGEX.source;

function pad(n: number): string {
	return String(n).padStart(2, "0");
}

function ymd(date: Date): string {
	return `${date.getFullYear()}${pad(date.getMonth() + 1)}${pad(date.getDate())}`;
}

/** Build a six-character base-36 uppercase random suffix. */
function randomSuffix(): string {
	const bytes = randomBytes(6);
	const out: string[] = [];
	for (const byte of bytes) {
		out.push((byte % 36).toString(36).toUpperCase());
	}
	return out.join("");
}

/**
 * Mint a fresh ID. The date defaults to `new Date()`; tests
 * pass a fixed date for stable output.
 */
export function mintId(prefix: IdPrefix, date: Date = new Date()): string {
	return `${prefix}-${ymd(date)}-${randomSuffix()}`;
}

/** How many ids a mint tries for one whose tag is free. */
const MINT_TRIES = 8;

/**
 * Mint a fresh id whose tag ends none of `names`, the names of the
 * folders a store already holds. A tag is its cell's address and what
 * a session types for its hypha, so a second record under one tag, of
 * any day and under either prefix, would be answered for the first. A
 * tag is taken by chance about once in two thousand million mints, so
 * the few tries are never all spent; were they, the last id stands.
 */
export function mintUnused(
	prefix: IdPrefix,
	names: readonly string[],
	mint: (prefix: IdPrefix) => string = mintId,
): string {
	const taken = (id: string) =>
		names.some((name) => name.endsWith(id.slice(id.lastIndexOf("-"))));
	let id = mint(prefix);
	for (let tries = 1; tries < MINT_TRIES && taken(id); tries += 1)
		id = mint(prefix);
	return id;
}

/** Quick validation: is this string a valid ID? */
export function isId(text: string): boolean {
	return ID_REGEX.test(text);
}

/** Extract the prefix from an ID, or `undefined` for an invalid ID. */
export function prefixOf(id: string): IdPrefix | undefined {
	const match = ID_REGEX.exec(id);
	return match ? (match[1] as IdPrefix) : undefined;
}

/** Whether this is a hypha's long id, under either prefix it may open with. */
export function isHyphaId(text: string): boolean {
	const prefix = prefixOf(text);
	return prefix !== undefined && HYPHA_PREFIXES.includes(prefix);
}

/**
 * The id of the same hypha under the other prefix a hypha's id opens
 * with: its day and tag, kept through a rename from the one to the
 * other. None for anything that is no hypha's long id.
 */
export function twinOf(id: string): string | undefined {
	const [, prefix, day, tag] = ID_REGEX.exec(id) ?? [];
	const other = HYPHA_PREFIXES.find((one) => one !== prefix);
	return isHyphaId(id) && other !== undefined
		? `${other}-${day}-${tag}`
		: undefined;
}

/** Whether two ids name one hypha: the same id, or a hypha's two. */
export function sameHypha(one: string, other: string): boolean {
	return one === other || twinOf(one) === other;
}

/**
 * The order two ids were made in, for a sort: by the day each names,
 * then its tag, whatever prefix each opens with. Sorted as plain text,
 * every id under the newer prefix would come before every older one.
 */
export function madeOrder(one: string, other: string): number {
	const made = (id: string) => id.slice(id.indexOf("-") + 1);
	const [a, b] = [made(one), made(other)];
	return a < b ? -1 : a > b ? 1 : 0;
}

/**
 * Whether `leading`, the hypha a record names above it, is the one
 * `asked` for: neither names one, or both name one hypha.
 */
export function sameLeading(
	leading: string | null,
	asked: string | null,
): boolean {
	return leading === null || asked === null
		? leading === asked
		: sameHypha(leading, asked);
}

/**
 * Whether a name opens as a hypha's long id does, for a reader that
 * asks no more of it than its prefix.
 */
export function opensAsHyphaId(text: string): boolean {
	return HYPHA_PREFIXES.some((prefix) => text.startsWith(`${prefix}-`));
}

/**
 * The kind of document an id names by its prefix, whichever of the
 * kind's two it opens with, or nothing for a hypha's id and for a name
 * that opens as no document's does. It asks no more of the name than
 * its prefix, since a reader of a file's name or a typed word has no
 * whole id to hold it to.
 */
export function documentKindOf(
	id: string,
):
	| (typeof DOCUMENT_PREFIX_KIND)[keyof typeof DOCUMENT_PREFIX_KIND]
	| undefined {
	const prefix = id.slice(0, id.indexOf("-"));
	return Object.hasOwn(DOCUMENT_PREFIX_KIND, prefix)
		? DOCUMENT_PREFIX_KIND[prefix as keyof typeof DOCUMENT_PREFIX_KIND]
		: undefined;
}

/** The folder of its hypha's a kind of document is kept in. */
const KIND_FOLDER = {
	plan: "plans",
	research: "research",
	brief: "briefs",
	report: "reports",
} as const;

/**
 * The folder of its hypha's a document is kept in, by its id's prefix,
 * or nothing for an id that is no document's.
 */
export function documentFolderOf(id: string): string | undefined {
	const kind = documentKindOf(id);
	return kind && KIND_FOLDER[kind];
}

/** Extract the date portion (YYYYMMDD) from an ID, or `undefined`. */
export function dateOf(id: string): string | undefined {
	const match = ID_REGEX.exec(id);
	return match ? match[2] : undefined;
}

/** Find every valid ID in a body of text. */
export function findIds(text: string): string[] {
	// We need a no-anchor flavour of the regex so it can
	// scan the middle of a string. The `\b` boundary keeps
	// us from matching IDs embedded inside longer tokens.
	const scan = new RegExp(`\\b${ID_REGEX_BODY}\\b`, "g");
	const out: string[] = [];
	const seen = new Set<string>();
	for (const m of text.matchAll(scan)) {
		if (!seen.has(m[0])) {
			seen.add(m[0]);
			out.push(m[0]);
		}
	}
	return out;
}

/** Where in a text an ID stands: the ID, and its start and end offsets. */
export interface IdSpan {
	id: string;
	start: number;
	end: number;
}

/** Find every ID in a body of text, with where each one stands. */
export function findIdSpans(text: string): IdSpan[] {
	const scan = new RegExp(`\\b${ID_REGEX_BODY}\\b`, "g");
	return [...text.matchAll(scan)].map((m) => ({
		id: m[0],
		start: m.index,
		end: m.index + m[0].length,
	}));
}

/**
 * How an inline ID mention reads. A bare `QEST-...` reads
 * as a `reference`. An id preceded by the `→` sigil
 * (after optional whitespace) reads as `produced`: the
 * containing document is the work that produced the
 * mentioned id.
 */
export type IdMentionRelation = "produced" | "reference";

export interface IdMention {
	id: string;
	relation: IdMentionRelation;
}

/**
 * Find every ID in a body of text and classify each
 * mention as a bare reference or a produced-by sigil hit.
 * When the same id appears more than once, the strongest
 * relation wins: a single `→ ID` anywhere upgrades the
 * record from `reference` to `produced`.
 */
export function findIdsWithRelation(text: string): IdMention[] {
	const scan = new RegExp(`\\b${ID_REGEX_BODY}\\b`, "g");
	const seen = new Map<string, IdMentionRelation>();
	const order: string[] = [];
	for (const m of text.matchAll(scan)) {
		const id = m[0];
		const start = m.index ?? 0;
		const relation = sigilBefore(text, start) ? "produced" : "reference";
		const prev = seen.get(id);
		if (prev === undefined) {
			order.push(id);
			seen.set(id, relation);
			continue;
		}
		if (prev === "reference" && relation === "produced") {
			seen.set(id, relation);
		}
	}
	return order.map((id) => ({
		id,
		relation: seen.get(id) ?? "reference",
	}));
}

function sigilBefore(text: string, idStart: number): boolean {
	// Walk backwards past whitespace; if we hit a → with
	// nothing but whitespace in between, the id reads as
	// `produced`. Anything else (text, punctuation, line
	// boundary) means bare reference.
	let i = idStart - 1;
	while (i >= 0 && /\s/.test(text[i] ?? "")) i--;
	return i >= 0 && text[i] === "\u2192";
}
