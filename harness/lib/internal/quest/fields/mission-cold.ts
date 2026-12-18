/**
 * Whether a mission reads cold: whether its purpose and what ends it
 * say what the cell is for to someone who has not followed its work.
 *
 * Joel asked a cell what it was for, or for a better title, about
 * thirty times in December 2026 («what is your purpose, what have you
 * accomplished towards it, and what is left to do?», 14 December). A
 * mission is meant to answer that from the record, with no cell
 * asked, and one that leans on a name a session coined does not: a
 * quest's or a document's id, a cell's address, a message's or a
 * commit's id, a file's path and a span of code each say something
 * only to whoever was there. So this names which of those a text
 * holds, and a mission that holds none reads cold.
 *
 * It is a rule over the text and no judgement of the sentence: a
 * purpose can name none of them and still say little, and whether he
 * could act on it is his to say. What it catches is what a rule can,
 * and roughly: three words joined by slashes read as a path, a site
 * named with a file's ending as a file, and an id in other letters
 * than the ones minted is missed.
 */

import { isAddressShaped } from "../../../mesh/address.ts";
import type { Stated } from "./mission.ts";

/** A kind of name a session coined, which the person can't read cold. */
export type Coined = "document" | "address" | "id" | "path" | "code";

/** A quest's or a document's id, as the quest system mints one. */
const DOCUMENT = /\b[A-Z]{4}-\d{8}-[A-Z0-9]{6}\b/iu;

/**
 * A word shaped as a cell's address that no person writes as a word:
 * six or eight capitals and digits holding one of each. One of
 * capitals alone reads as a word (`GITHUB`), and so does one of
 * capitals with a number after them (`SHA256`, `BASE64`), so each is
 * an address only where the caller knows a cell by it.
 */
const MINTED =
	/\b(?=[A-Z0-9]*\d)(?=[A-Z0-9]*[A-Z])(?![A-Z]+\d+\b)(?:[A-Z0-9]{6}|[A-Z0-9]{8})\b/u;

/**
 * A message's or a commit's id: seven to forty lower-case hex digits
 * holding a digit and a letter, so no word (`defaced`) and no number
 * is one, nor a name of letters with a number after them (`ed25519`).
 */
const HEX_ID =
	/\b(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])(?![a-f]+\d+\b)[0-9a-f]{7,40}\b/u;

/**
 * The endings of the files a session names: code, records and
 * documents. Not `nix` or `js`, which end the names of things he
 * knows by them, a repository's and a runtime's.
 */
const FILE_ENDINGS =
	"md|ts|mjs|rs|sh|py|json|jsonl|toml|yaml|yml|sql|txt|lock|qml";

/**
 * A file's path: one that opens at the root, the home or the folder
 * it is said in, a folder said with its closing slash, one of three
 * parts or more, or a name with a file's ending. A repository said as
 * its owner and name (`owner/name`) is none of them, since he names
 * those himself; nor is a date written with slashes, or `w/` for
 * with.
 */
const PATH = new RegExp(
	[
		String.raw`(?:^|[\s(])(?:~|\.{1,2})?/[\w.-]+`,
		String.raw`\b[\w.-]{2,}/(?=\s|$|[,;:)]|[.?!'"](?:\s|$))`,
		String.raw`\b(?!\d+/\d+/\d+\b)[\w.-]+/[\w.-]+/[\w.-]+`,
		String.raw`\b[\w-]+\.(?:${FILE_ENDINGS})\b`,
	].join("|"),
	"u",
);

/** A link, which says where a thing is and is no path of a session's. */
const LINK = /\bhttps?:\/\/\S+/u;

/**
 * A span of code, as markdown marks one: a mark alone is one too,
 * since a text that holds any is said to hold code.
 */
const CODE = /`[^`]*`?/u;

/** Each word of `text` that could be an address, as it is written. */
const wordsOf = (text: string) => text.match(/\b[A-Za-z0-9]+\b/gu) ?? [];

/** `text` with a blank where each match of `shape` stood. */
const without = (text: string, shape: RegExp) => text.split(shape).join(" ");

/** Every stretch of `text` that reads as `shape`, as it is written. */
const eachOf = (text: string, shape: RegExp) =>
	text.match(new RegExp(shape.source, `${shape.flags}g`)) ?? [];

/**
 * A path as a sentence names it: what stood before it to mark its
 * start, and the full stop that closes the sentence, are no part.
 */
const pathNamed = (found: string) =>
	found.replace(/^[\s(]/u, "").replace(/\.+$/u, "");

/** The coined names of one kind a text holds, each as it is written. */
export interface CoinedNames {
	readonly kind: Coined;
	readonly names: readonly string[];
}

/**
 * The coined names `text` holds, by kind in the order above, each as
 * the text writes it and once; none where it reads cold. `addresses`
 * are the cells known by address, in capitals, which catches one
 * written in letters alone. A refusal names them, since a cell told
 * only the kind had to guess which word of its sentence was meant.
 */
export function coinedNames(
	text: string,
	addresses: ReadonlySet<string> = new Set(),
): CoinedNames[] {
	const known = wordsOf(text).filter(
		(word) => isAddressShaped(word) && addresses.has(word.toUpperCase()),
	);
	// A link's parts read as a path's and its digits as an id's.
	const plain = without(text, LINK);
	const held: [Coined, readonly string[]][] = [
		["document", eachOf(text, DOCUMENT)],
		// A document's id ends in six capitals and digits, which is no address.
		["address", [...known, ...eachOf(without(plain, DOCUMENT), MINTED)]],
		["id", eachOf(plain, HEX_ID)],
		["path", eachOf(plain, PATH).map(pathNamed)],
		["code", eachOf(text, CODE)],
	];
	return held.flatMap(([kind, names]) =>
		names.length === 0 ? [] : [{ kind, names: [...new Set(names)] }],
	);
}

/**
 * The kinds of coined name `text` holds, each once, in the order
 * above; none where it reads cold. `addresses` are the cells known by
 * address, in capitals.
 */
export function coinedIn(
	text: string,
	addresses: ReadonlySet<string> = new Set(),
): Coined[] {
	return coinedNames(text, addresses).map(({ kind }) => kind);
}

/** The kinds of coined name each half of a mission holds. */
export interface CoinedByHalf {
	readonly purpose: readonly Coined[];
	readonly end: readonly Coined[];
}

/**
 * The kinds of coined name the purpose of `stated` holds and those
 * what ends it holds. A cell asked to say its mission again cold is
 * told by half, since each half is said again by a parameter of its
 * own and one left unsaid is kept as it stood. A cell that stands
 * with no end says so in one of three plain words, which hold none.
 */
export function coinedByHalf(
	stated: Stated,
	addresses: ReadonlySet<string> = new Set(),
): CoinedByHalf {
	const end = "when" in stated.end ? stated.end.when : "";
	return {
		purpose: coinedIn(stated.purpose, addresses),
		end: coinedIn(end, addresses),
	};
}

/** Each kind of coined name, as a cell is told its mission holds one. */
const COINED_SAID: Record<Coined, string> = {
	document: "a document's id",
	address: "a cell's address",
	id: "an id",
	path: "a path",
	code: "code",
};

/**
 * What a cell is told as it is asked for a mission, so the first it
 * states reads cold: told only once one held a coined name, 39 of
 * the 365 missions live cells stated on 18 December held one, those
 * new cells had stated minutes before among them.
 */
export const SAID_PLAINLY =
	"say what a thing is, never its id, a cell's address, a path or code: a statement that holds one is refused";

/**
 * What a cell is told beside how it states its mission anew on a
 * word, said after «that word as it was said». A word that changes a
 * mission often names a cell by its address, and a cell that
 * gave its new end in that word's own terms was refused it: four
 * times in four sessions on one machine on 18 December, the day the
 * refusal began, each a turn spent saying it again.
 */
export const NAMES_IN_REASON =
	"a name that word holds (an id, a cell's address, a path, code) is kept in `reason` alone: `note` and `until` say what the thing is, or are refused";

const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/** The kinds `held`, as one phrase a cell reads: "a path and code". */
export function coinedSaid(held: readonly Coined[]): string {
	return SAID_TOGETHER.format(held.map((kind) => COINED_SAID[kind]));
}

/**
 * The names `held`, as one phrase a cell reads, each kind with the
 * names of it in brackets: "a cell's address (K3STR1) and code
 * (`run`)".
 */
export function namesSaid(held: readonly CoinedNames[]): string {
	return SAID_TOGETHER.format(
		held.map(({ kind, names }) => `${COINED_SAID[kind]} (${names.join(", ")})`),
	);
}

/**
 * Whether `stated` reads cold: neither its purpose nor what ends it
 * holds a coined name.
 */
export function readsCold(
	stated: Stated,
	addresses: ReadonlySet<string> = new Set(),
): boolean {
	const held = coinedByHalf(stated, addresses);
	return held.purpose.length === 0 && held.end.length === 0;
}
