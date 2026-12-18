/**
 * The taints a sprout says its work tolerates: how each key goes to
 * mycelium, the one shape a key is held to, and what is read of a
 * refusal that speaks of them.
 *
 * A machine declares a taint to keep work off it, each under a key,
 * and its node refuses a start that names the machine in words ending
 * `ask again with --tolerate KEY`, once for each key
 * (mycelium's placement/said.rs). `mycelium sprout` takes the flag,
 * so a sprout asked from pi says the keys too.
 *
 * The keys are the node's to judge. Nothing here lists one or refuses
 * one by its name: a key is held only to one plain word, as the node
 * writes each it tells a flag for, so no word of a model's reads to
 * mycelium as more of the call than a key.
 *
 * A start that says a key is never asked without it, unlike the words
 * a sprout is asked once more without (sprout-left-out.ts): weighed
 * as work that tolerates nothing, the machine it names refuses it
 * again, or it lands on another. So a mycelium or a node from before
 * the word begins nothing, and the answer says so.
 */

import { isRecord } from "../internal/record.ts";
import { shownLines } from "./shown-line.ts";

/** The flag mycelium takes one key a sprout's work tolerates by. */
export const TOLERATE_FLAG = "--tolerate";

/**
 * One plain word, as a node holds each key it tells a flag for
 * (`one_word` in mycelium's placement/said.rs): letters, digits and
 * hyphens alone, opening with no hyphen.
 */
const PLAIN_WORD = "[A-Za-z0-9][A-Za-z0-9-]*";

const ONE_PLAIN_WORD = new RegExp(`^${PLAIN_WORD}$`, "u");

/**
 * Why a start that says its work tolerates `keys` begins nothing, if
 * one of them is not one plain word: which, and the ask that works.
 * How many keys a start may say, and how long one may be, are
 * mycelium's to refuse in its own words.
 */
export function keysRefused(
	keys: readonly string[] | undefined,
): string | undefined {
	const at = (keys ?? []).findIndex((key) => !ONE_PLAIN_WORD.test(key));
	if (at < 0) return undefined;
	return `key ${at + 1} of tolerates is not one plain word, of letters, digits and hyphens alone and opening with a letter or a digit, so nothing was asked. Ask again with each key as the refusal that named it wrote it, or with tolerates left out, which tolerates nothing.`;
}

/**
 * The words `mycelium sprout` is run with for the `keys` a sprout
 * says its work tolerates: a flag for each, joined to its key, in the
 * order said, and none where it says none.
 */
export function tolerateArguments(
	keys: readonly string[] | undefined,
): string[] {
	return (keys ?? []).map((key) => `${TOLERATE_FLAG}=${key}`);
}

/** Why nothing began where this machine's mycelium is from before the flag. */
export const TAKES_NO_TOLERATE =
	"this machine's mycelium is from before a sprout said what its work tolerates (--tolerate), so nothing was asked and nothing began: a start that says a key is never asked without it, since it would be weighed as work that tolerates nothing. Ask again naming no machine and no key, which lets the node choose a machine that takes the work as it is";

/**
 * How `mycelium sprout --tolerate` opens what it says where the node
 * it asked is from before the word (`BEFORE_TOLERATE` in mycelium's
 * main/sprouting.rs): that node refused the whole ask, so nothing
 * began, and the command asked nothing in its stead.
 */
const NODE_IS_OLDER =
	"the node here is older than a sprout's --tolerate, so nothing was started";

/**
 * The most characters of those words said on. They are the command's
 * own, and they end on who is told, so they are kept past what a
 * node's refusal is quoted in.
 */
const MOST_OLDER = 2000;

/**
 * What the command said of a node from before a sprout said what it
 * tolerates, whole and as it shows, where `reply`, the line it
 * printed as its answer, is that refusal; nothing of any other line.
 * The words are read only where they open the refusal, the command's
 * own: one that relays them further in is another machine's.
 */
export function nodeIsOlder(reply: string | undefined): string | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(reply ?? "");
	} catch {
		// Not JSON, so not the refusal the command prints.
		return undefined;
	}
	const refused = isRecord(answer) ? answer.Err : undefined;
	if (typeof refused !== "string") return undefined;
	const said = shownLines(refused, MOST_OLDER);
	return said.startsWith(NODE_IS_OLDER) ? said : undefined;
}

/** How a refusal ends where each of its reasons is a taint a key lifts. */
const ASKS_AGAIN = new RegExp(
	`: ask again with((?: ${TOLERATE_FLAG} ${PLAIN_WORD})+)$`,
	"u",
);

/**
 * The keys `refusal` ends by saying to ask again with, in its order,
 * and none where it ends any other way: a node tells the flags only
 * where saying them changes its answer, and writes each key as one
 * plain word. A refusal cut for its length ends on no flag, and is
 * said as it came.
 */
export function keysAskedFor(refusal: string): string[] {
	const flags = ASKS_AGAIN.exec(refusal)?.[1] ?? "";
	return flags.split(" ").filter((word) => word && word !== TOLERATE_FLAG);
}
