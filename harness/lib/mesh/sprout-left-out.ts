/**
 * The words a sprout is asked once more without, and what its answer
 * says of each that never left: what a session says of its person
 * and of the models they named to it, and the id it minted for the
 * hypha the start's session makes.
 *
 * Each is left out at one of two places. This machine's mycelium
 * refuses a flag it is from before, in its parser and so before any
 * node is asked, and the start is asked again without it (sprout.ts).
 * Its node refuses a key it is from before, and mycelium asks that
 * node once more without the key itself, saying so on stderr. Either
 * way the start begins as it would have before the word, so its
 * asker is told which word went nowhere and never acts as if it went.
 */

/** What a start that began says was left out of its ask. */
export interface LeftOut {
	/**
	 * Its word that the person is behind its asker, since this
	 * machine's mycelium or its node takes none: the session it starts
	 * is held to the person's list.
	 */
	readonly behindUnsaid?: true;
	/**
	 * The id its asker minted for its session's hypha, since this
	 * machine's mycelium or its node takes none: the session makes
	 * that hypha under an id of its own, so the id's tag is not the
	 * address its cell stands as.
	 */
	readonly madeAsUnsaid?: true;
	/**
	 * The models the person named to its asker, since this machine's
	 * mycelium or its node takes none: the session it starts is told
	 * of none, and names another model only where they name it there.
	 */
	readonly personsModelUnsaid?: true;
}

/** The flag mycelium takes the id a start's hypha is made under by. */
export const MADE_AS_FLAG = "--quest-as";

/**
 * The most words a node hands a session a seed for, counted as a
 * string counts them (SEED_MOST in mycelium/src/sprout.rs), which is
 * the most a session's reader takes (quest/sessions/sprout-seed.ts).
 * It stood at 4000 until every node a start is asked of held a brief
 * whole: a node's rose on 17 December 2026, and each follows main
 * within the hour. Held lower, a start of longer words names no id, a
 * worker's lane is then handed no seed, and its model copies the
 * whole brief out as its hypha's note before its first act, 10.9 ms a
 * token. It rises again only after a node's does: raised sooner, a
 * start names an id its node then leaves out.
 */
const SEED_HOLDS = 16_384;

/** The longest link that reader takes, as the URL it parses to. */
const LINK_HOLDS = 2000;

/** Words that are a link alone, which a seed carries as its link. */
const LONE_LINK = /^https?:\/\/\S+$/u;

/**
 * Whether the seed a node makes of `words` reaches its session, and
 * so an id laid in it. A node leaves out the seed of words past
 * what one holds, and a session's reader drops a seed whose link
 * runs past what it takes, the id going with either and no answer
 * saying so: a start of such words names no id.
 */
export function seedReaches(words: string): boolean {
	const said = words.trim();
	if (!LONE_LINK.test(said)) return said.length <= SEED_HOLDS;
	try {
		return new URL(said).href.length <= LINK_HOLDS;
	} catch {
		// No URL at all, which the reader drops the seed for too.
		return false;
	}
}

/**
 * Each word a sprout is asked once more without: its key on the
 * sprout, the flag mycelium takes it under, how an answer says it was
 * left out, and how mycelium says, as it asks, that its node is from
 * before the word, so it asks that node once more without it.
 */
export const ASKED_WITHOUT = [
	{
		key: "behind",
		flag: "--behind",
		left: "behindUnsaid",
		node: /^mycelium sprout: the node here is from before a sprout said the person is behind it, /mu,
	},
	{
		key: "madeAs",
		flag: MADE_AS_FLAG,
		left: "madeAsUnsaid",
		node: /^mycelium sprout: the node here is from before a sprout said the id its hypha is made under, /mu,
	},
	{
		key: "personsModel",
		flag: "--persons-model",
		left: "personsModelUnsaid",
		node: /^mycelium sprout: the node here is from before a sprout said which models the person named, /mu,
	},
] as const;

/**
 * What mycelium's own asking again left out of the sprout `asked`, by
 * what it wrote on `stderr`: each word the sprout said that mycelium
 * says its node is from before. A word the sprout never said was
 * never left out, whatever a line says.
 */
export function leftByNode(
	asked: {
		readonly behind?: true;
		readonly madeAs?: string;
		readonly personsModel?: readonly unknown[];
	},
	stderr: string,
): LeftOut {
	const left: { -readonly [Key in keyof LeftOut]: true } = {};
	for (const word of ASKED_WITHOUT) {
		if (asked[word.key] !== undefined && word.node.test(stderr)) {
			left[word.left] = true;
		}
	}
	return left;
}
