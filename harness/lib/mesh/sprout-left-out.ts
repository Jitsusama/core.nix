/**
 * The words a sprout is asked once more without, and what its answer
 * says of each that never left: what a session says of its person
 * and of the models they named to it, the id it minted for the
 * hypha the start's session makes, and the kind of work it hands
 * over.
 *
 * Each is left out at one of two places. This machine's mycelium
 * refuses a flag it is from before, in its parser and so before any
 * node is asked, and the start is asked again without it (sprout.ts).
 * Its node refuses a key it is from before, and mycelium asks that
 * node once more without the key itself, saying so on stderr. Either
 * way the start begins as it would have before the word, so its
 * asker is told which word went nowhere and never acts as if it went.
 *
 * The keys of the taints a start's work tolerates are none of these:
 * asked without them it is another start, so it is never asked so
 * (sprout-tolerates.ts).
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
	/**
	 * The kind of work it hands over, since this machine's mycelium
	 * or its node takes none: the session runs on what its machine
	 * starts one on.
	 */
	readonly kindUnsaid?: true;
}

/** The flag mycelium takes the id a start's hypha is made under by. */
export const MADE_AS_FLAG = "--quest-as";

/**
 * The most words a node hands a session a seed for, counted as a
 * string counts them (SEED_MOST in mycelium/src/sprout.rs), which is
 * the most a session's reader takes (quest/sessions/sprout-seed.ts).
 * It stood at 4000 until a node held a brief whole: a node's rose on
 * 17 December 2026 (core#13887), and a worker's machine follows main
 * within the hour. Held lower, a start of longer words names no id, a
 * worker's lane is then handed no seed, and its model copies the
 * whole brief out as its hypha's note before its first act, 10.9 ms a
 * token. It rises again only after a node's does: raised sooner, a
 * start names an id its node then leaves out.
 */
const SEED_HOLDS = 16_384;

/**
 * The most words a start asked at a node's own socket names an id
 * for: what a node held before a seed held a brief. A person's
 * machine follows main when it is switched, not within the hour: on
 * 17 December 2026 the laptop's node was ten hours behind the bound's
 * rise, and a start of longer words that named an id there said an
 * address nothing stood as. A sprout there is handed its seed whether
 * or not it names an id, so only the address said ahead waits on
 * this. It goes once no machine a person sits at runs a node from
 * before core#13887.
 */
const OWN_NODE_HOLDS = 4000;

/**
 * The door a start is asked at: a worker's, whose machine follows
 * main within the hour, or a node's own socket.
 */
export type AskedAt = "worker" | "own";

/** The longest link that reader takes, as the URL it parses to. */
const LINK_HOLDS = 2000;

/** Words that are a link alone, which a seed carries as its link. */
const LONE_LINK = /^https?:\/\/\S+$/u;

/**
 * Whether the seed a node makes of `words` reaches its session, and
 * so an id laid in it. A node leaves out the seed of words past
 * what one holds, and a session's reader drops a seed whose link
 * runs past what it takes, the id going with either and no answer
 * saying so: a start of such words names no id. What a node holds is
 * judged by the door the start is asked `at`.
 */
export function seedReaches(words: string, at: AskedAt): boolean {
	const said = words.trim();
	const holds = at === "worker" ? SEED_HOLDS : OWN_NODE_HOLDS;
	if (!LONE_LINK.test(said)) return said.length <= holds;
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
 * before the word, so it asks that node once more without it. A
 * node's own refusal of a kind, where mycelium asks it no second
 * time, is read by whoever said the kind (sprout-kind.ts).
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
	{
		key: "kind",
		flag: "--kind",
		left: "kindUnsaid",
		node: /^mycelium sprout: the node here is from before a sprout said its kind of work, /mu,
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
		readonly kind?: string;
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
