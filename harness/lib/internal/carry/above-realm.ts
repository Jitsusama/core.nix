/**
 * Whether the README of a hypha above a carried one may leave this
 * machine: only where it names the node's realm as its own, asked
 * where the machine is one nothing made.
 *
 * A carry takes, whole, the README of each hypha the carried one
 * names above it (above.ts): the one it works to, a named
 * orchestrator, its parent, and so on up from each it takes. Any cell
 * sets each of those names by one call, and a person's machine keeps
 * hyphae that are none of the realm's work, their own among them. So
 * a hypha of the realm's that named one of those took its README to a
 * machine made to work, and nothing asked whose words they were.
 *
 * The node asks that of the carried session before it lets it go
 * (mycelium's node/document/leaves.rs): its hypha's README names the
 * node's realm, on the one line of its front matter that begins so,
 * to the letter. This asks the same of each README above, however it
 * was reached: a parent is set by one call as the others are, and the
 * walk goes on up from whatever it took, so a README held to nothing
 * because of the name that led to it would let the next one through.
 * One that doesn't pass is left and named with why, as every README a
 * carry leaves is (above-left.ts).
 *
 * It is asked only on a machine nothing made, as the node asks: what
 * stands on a machine made to work was started there by the realm or
 * judged as it left another, and a judge there would leave the rules
 * of every hypha above that names no realm each time such a machine
 * is emptied. This machine is one made where it names its node's
 * worker socket (away/room.ts), the sign an arrival lays these
 * READMEs by; where it names none, each is asked. Unlike the node it
 * asks whatever machine the carry goes to, since which machines are
 * the person's own only the node holds: a carry between two of those
 * leaves what the node would let go, and the arrival there lays none.
 *
 * What it can't do. It is a second reader of the realm line beside
 * the node's, to be one ask of the node once that is there to ask. A
 * README is a file a fenced command can write, so the line is no
 * proof against a session that means to lie. The realm it holds to
 * is the one this process's login names, which is the node's only
 * where the node or the person started it so. And it reads the text
 * as decoded, so bytes that are no UTF-8, which the node takes as no
 * README, are read here as the marks they became.
 *
 * The node reads the line a second way for a session whose realm a
 * starter chose: such a session is shown on any hypha whose README
 * says no other realm ({@link namesAnotherRealm}). No carry asks
 * that; what holds a line the person typed to a session shown to be
 * of its realm does (extensions/line-needs-workflow/shown.ts), from
 * here so the two readings of the line stay beside each other. That
 * road reads one line more, which no node does: the starter's word
 * a README says chose its hypha's realm ({@link realmChosenIn}),
 * held to the same strictness as the realm it stands beside.
 */

import { realmOf } from "../../mesh/node.ts";
import { onRoom } from "../away/room.ts";
import { REALM_CHOSEN_BY, starterWord } from "../quest/fields/realm-chosen.ts";
import type { WhyStays } from "./above.ts";

/** Why a README that doesn't name the node's realm is left. */
export const NOT_SHOWN =
	"its README doesn't name this node's realm as its own, so nothing shows its words may leave this machine";

/** Why every README is left where no realm is named to hold one to. */
export const NO_REALM_HERE =
	"no realm is named here for its README to be held to, so nothing shows its words may leave this machine";

/** The key of the line that names a hypha's realm. */
const KEY = "realm:";

/** The line that opens front matter, and the one that closes it. */
const FENCE = "---";

/**
 * What the node trims as a blank: Unicode's White_Space, as Rust's
 * `trim` reads it. JavaScript's own takes a byte order mark for one
 * and a next-line mark for none, so a name the node refuses would
 * pass here.
 */
const BLANKS: ReadonlySet<number> = new Set([
	0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x20, 0x85, 0xa0, 0x1680, 0x2000, 0x2001,
	0x2002, 0x2003, 0x2004, 0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a,
	0x2028, 0x2029, 0x202f, 0x205f, 0x3000,
]);

/** `text` without the blanks that open or end it, as the node trims. */
function trimmed(text: string, both = true): string {
	let end = text.length;
	while (end > 0 && BLANKS.has(text.charCodeAt(end - 1))) end--;
	let start = 0;
	while (both && start < end && BLANKS.has(text.charCodeAt(start))) start++;
	return text.slice(start, end);
}

/** Whether `line` is a fence of front matter, blanks after it aside. */
function fences(line: string): boolean {
	return trimmed(line, false) === FENCE;
}

/**
 * What follows `key`, `realm:` unless another is asked, on each line
 * of the front matter of `readme` that begins so, trimmed, and
 * whether that front matter closes, as the node reads both of a
 * realm (its `realms_in`). None of text that holds a NUL or opens no
 * front matter on its first line.
 */
function realmsSaidIn(
	readme: string,
	key = KEY,
): { readonly said: readonly string[]; readonly closed: boolean } | undefined {
	if (readme.includes("\0")) return undefined;
	const [first, ...lines] = readme.split("\n");
	if (first === undefined || !fences(first)) return undefined;
	const closes = lines.findIndex(fences);
	const said = (closes < 0 ? lines : lines.slice(0, closes))
		.filter((line) => line.startsWith(key))
		.map((line) => trimmed(line.slice(key.length)));
	return { said, closed: closes >= 0 };
}

/**
 * What follows `key` on the one line of the front matter of `readme`
 * that begins so, where that can be told for sure: the front matter
 * closes, and the key is on one line with something after it.
 */
function saidOnce(readme: string, key = KEY): string | undefined {
	const read = realmsSaidIn(readme, key);
	if (read === undefined || !read.closed) return undefined;
	const [one] = read.said;
	return read.said.length === 1 && one !== "" ? one : undefined;
}

/**
 * The realm `readme` names as its hypha's own, read as the node reads
 * it: what follows `realm:` on the one line of its front matter that
 * begins so, trimmed and to the letter. None where that can't be told
 * for sure: text that holds a NUL, front matter that doesn't open on
 * the first line or never closes, and the key on no line, on more
 * than one, or with nothing after it. A word quoted or followed by a
 * note is given as written, which is no realm's name.
 */
export function realmNamedIn(readme: string): string | undefined {
	return saidOnce(readme);
}

/**
 * The starter's word `readme` says chose its hypha's realm: what
 * follows `realm-chosen-by:` on the one line of its front matter that
 * begins so (lib/internal/quest/fields/realm-chosen.ts), read as
 * strictly as the realm it stands beside and held to a starter's
 * word in a presence's own shape. None where that can't be told for
 * sure, which a hypha made before the line was written is among.
 */
export function realmChosenIn(readme: string): string | undefined {
	return starterWord(saidOnce(readme, `${REALM_CHOSEN_BY}:`));
}

/**
 * Whether `readme` says a realm that is not `realm`, read as the node
 * reads it (its `names_another`): any line of its front matter that
 * begins `realm:` is followed by something other than `realm` to the
 * letter, a word quoted, one with a note after it and nothing at all
 * among them, whether or not the front matter closes. One that says
 * the key on no such line, and text that holds a NUL or opens no
 * front matter, says none.
 */
export function namesAnotherRealm(readme: string, realm: string): boolean {
	return realmsSaidIn(readme)?.said.some((one) => one !== realm) ?? false;
}

/**
 * Why a README may not leave a machine whose node serves `realm`, or
 * nothing where it may: it names that realm as its own
 * ({@link realmNamedIn}). Every README stays where no realm is named.
 */
export function heldToRealm(realm: string | undefined): WhyStays {
	if (realm === undefined) return () => NO_REALM_HERE;
	return (readme) => (realmNamedIn(readme) === realm ? undefined : NOT_SHOWN);
}

/**
 * What a carry from this machine asks of each README above the hypha
 * it takes, by what `env` says of the machine: nothing on a machine
 * made to work, and elsewhere that it name the realm its node is
 * asked in ({@link heldToRealm}).
 */
export function aboveStaysHere(
	env: NodeJS.ProcessEnv = process.env,
): WhyStays | undefined {
	return onRoom(env) ? undefined : heldToRealm(realmOf(env));
}
