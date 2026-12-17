/**
 * Whether anything may be posted in the person's name on a change.
 *
 * Every session posts under the person's own account, so whatever it
 * says on a colleague's change is read as the person's word. On 6
 * December a session approved a colleague's change overnight in Joel's
 * name, on a rule nobody had given it: "that could have been something
 * that I really wouldn't want to land". And of a plain comment: "it can
 * give them hope that i support the work in some way". So on a change
 * the person did not write nothing is posted at all, no verdict,
 * finding, reply or reaction, unless its author is on a list the person
 * keeps (`review.posting.authors`), within what the entry is scoped to:
 * a repository, and paths every file the change touches must lie under.
 * With no list kept, that is every change but their own.
 *
 * Reading such a change, and drafting a review of it for the person
 * alone, are untouched: the rule is about what reaches the host. It is
 * asked where a read or a draft begins, so that no review is written
 * toward a publish that will be refused, and again by each tool that
 * would post (extensions/review-integration/posting.ts).
 *
 * Acting on such a change beyond its conversation, as `review_offer`
 * does, is refused for every author but the person, whatever the list
 * says: {@link actingOn}. Unless a line they typed asks for the act
 * (asked-acts.ts), which is their word for it as their ask for a
 * review is.
 *
 * And a change one of the accounts the person calls their own wrote
 * (`review.posting.own`: an agent's service account, a bot of theirs)
 * is their own, for a post and for an act alike.
 *
 * One more thing opens a post: the person behind the session. Joel,
 * the same day, asked a session for "a quality review on each" of two
 * changes by a colleague he would not list, and the rule refused them.
 * Whether they are behind a session is read from its log and its node
 * and never from what their words say
 * (lib/internal/session/person-behind.ts); the caller asks it
 * (extensions/review-integration/posting.ts). What is read of their
 * words here is only which changes a line names ({@link namedOn},
 * {@link isNamed}, {@link changeKey}), for an act they typed for.
 */

/** An apostrophe as it is typed, well or badly. */
export const APOSTROPHE = "['\u2019\u2018`;]";

/** A word that says no, as it stands before what it turns down. */
export const NO = `(?:don${APOSTROPHE}?t|(?:does|did|should|would|could|ca|wo|must|is|are|was|have|has)n${APOSTROPHE}t|do\\s+not|cannot|not|never)`;

/** A change's page on a host: the host, the repository and the number. */
const CHANGE_LINK =
	/https?:\/\/([^\s/]+)\/([^\s?#]+?)\/(?:-\/)?(?:pull|pulls|merge_requests|pull-requests)\/(\d+)[^\s]*/gi;

/** A change as its host labels it: `owner/name#12`. */
const CHANGE_LABEL = /(?<![\w./-])([\w.-]+\/[\w.-]+)#(\d+)\b/g;

/** A change's name as a line holds it, by either: the source of a pattern. */
export const CHANGE_NAME = `(?:${CHANGE_LINK.source}|${CHANGE_LABEL.source})`;

/** A change a person named, by its link or as its host labels it. */
export interface NamedChange {
	/** The host its link named, in small letters; none for a label. */
	host?: string;
	/** Its repository as the host names it, in small letters. */
	repo: string;
	number: string;
}

/** The changes `text` links to, and `text` with each link blanked. */
function linked(text: string): { named: NamedChange[]; rest: string } {
	const named: NamedChange[] = [];
	const rest = text.replace(
		CHANGE_LINK,
		(_link, host: string, repo: string, number: string) => {
			named.push({
				host: host.toLowerCase(),
				repo: repo.toLowerCase(),
				number,
			});
			return " ";
		},
	);
	return { named, rest };
}

/**
 * The changes one typed line names, by a link or as `owner/name#12`,
 * and the line with each name blanked, since a name's own letters say
 * nothing.
 */
export function namedOn(line: string): { named: NamedChange[]; said: string } {
	const links = linked(line);
	const labelled: NamedChange[] = [];
	const said = links.rest.replace(
		CHANGE_LABEL,
		(_label, repo: string, number: string) => {
			labelled.push({ repo: repo.toLowerCase(), number });
			return " ";
		},
	);
	return { named: [...links.named, ...labelled], said };
}

/**
 * Which change a label and a page are, however either is spelled: its
 * repository in small letters and its number, read as {@link isNamed}
 * reads them, or nothing where neither says. No host is in it, so two
 * hosts' changes of one name share a key: what is kept by it errs
 * toward one change, never toward two.
 */
export function changeKey(change: {
	label: string;
	url?: string;
}): string | undefined {
	const here = spelled(change);
	return here === undefined ? undefined : `${here.repo}#${here.number}`;
}

/** The change a label of the form `owner/name#12`, or else a page, names. */
function spelled(change: {
	label: string;
	url?: string;
}): NamedChange | undefined {
	const label = /^([^#\s]+)#(\d+)$/.exec(change.label.trim());
	if (label === null) return pageOf(change.url);
	return { repo: (label[1] ?? "").toLowerCase(), number: label[2] ?? "" };
}

/** The change a page's link names, where there is a page and it names one. */
function pageOf(url: string | undefined): NamedChange | undefined {
	return url === undefined ? undefined : linked(url).named[0];
}

/**
 * Whether `change`, by its label and its page, is the change `named`:
 * the same repository, in any case, and number, read from a label of
 * the form `owner/name#12` or else from its page, and the same host
 * where both a link and a page say one.
 */
export function isNamed(
	named: NamedChange,
	change: { label: string; url?: string },
): boolean {
	const page = pageOf(change.url);
	const here = spelled(change);
	if (here?.repo !== named.repo || here.number !== named.number) return false;
	return (
		named.host === undefined ||
		page?.host === undefined ||
		named.host === page.host
	);
}

/** An author whose changes the person lets his sessions post on. */
export interface ListedAuthor {
	/** As the host names them: a login, or an address. Any case. */
	author: string;
	/**
	 * Where the entry holds: each the whole of a repository's key
	 * (`github:owner/name`) or what follows its provider's prefix
	 * (`owner/name`), in any case, never a part of another's name.
	 * Anywhere when left out.
	 */
	repos?: string[];
	/**
	 * The folders a change must stay inside for the entry to hold: every
	 * path it touches, a moved file's old place too, lies in or under
	 * one of them. Any path when left out.
	 */
	paths?: string[];
	/**
	 * Set where the entry holds only for a change its host says the
	 * person is asked to review now: "when specifically asked", as the
	 * person said of two authors on 16 December. A caller that can't say
	 * whether they are asked reads the entry without it.
	 */
	whenAsked?: true;
}

/** What is known of a change, to judge posting on it. */
export interface PostingFacts {
	/** Who wrote it, as its host names them. */
	author: string;
	/** Who is signed in to its host, where the host says. */
	signedIn: string | undefined;
	/** Why the host didn't say who is signed in, where it gave a reason. */
	unsaid?: string;
	/**
	 * The accounts beyond the signed-in one that are the person's own,
	 * as the host names them, in any case (`review.posting.own`).
	 */
	own?: readonly string[];
	/** Its repository's key, such as `github:Harbour/world`. */
	repo: string;
	/**
	 * The paths it touches, both places of a file it moves, read only
	 * where an entry's scope asks.
	 */
	paths: () => Promise<readonly string[]>;
	/**
	 * Whether its host says the person is asked to review it now, read
	 * only where an entry holds by that. Left out by a caller that has
	 * no way to say.
	 */
	asked?: () => Promise<boolean>;
}

/** Whether a session may post on a change, and why not. */
export type Posting =
	| {
			readonly may: true;
			/** The change is the person's own, so no list was read for it. */
			readonly own?: true;
	  }
	| {
			readonly may: false;
			readonly why: string;
			/** Why the change can't be told from the person's own, where it can't. */
			readonly untold?: string;
	  };

/** What a session may still do on a change it may not post on. */
const FOR_THE_PERSON =
	"Read it, and write for the person alone: review_draft's render shows a draft as a document.";

/** Whether two names a host gave are one, as hosts read them in any case. */
function same(one: string, other: string): boolean {
	return one.trim().toLowerCase() === other.trim().toLowerCase();
}

/** Whether `path` is `folder` or lies under it. */
export function within(path: string, folder: string): boolean {
	const base = folder.replace(/\/+$/, "");
	return path === base || path.startsWith(`${base}/`);
}

/**
 * Whether an entry's `named` repository is the one `key` names: the
 * whole key, or what follows its provider's prefix.
 */
function isRepo(key: string, named: string): boolean {
	const whole = key.trim().toLowerCase();
	const one = named.trim().toLowerCase();
	return one === whole || one === whole.slice(whole.indexOf(":") + 1);
}

/** How a change falls short of an entry that names its author and repository. */
const SHORT = {
	strays: "which this one doesn't",
	unjudged: "and this one shows no paths to judge it by",
} as const;

/** What is known of whose change it is. */
type Whose = Pick<PostingFacts, "author" | "signedIn" | "unsaid" | "own">;

/**
 * Whether the change is the signed-in person's own, or why that can't
 * be told, said as far as "so it can't be told from the person's own".
 */
function whose(facts: Whose): "own" | "another's" | { untold: string } {
	// Asked first: an account the person calls their own wrote it
	// whoever is signed in, and whether or not the host said.
	const author = facts.author.trim();
	if (author !== "" && facts.own?.some((one) => same(one, author))) {
		return "own";
	}
	if (facts.signedIn === undefined) {
		return {
			untold: `This change's host didn't say who is signed in${facts.unsaid ? ` (${facts.unsaid})` : ""}, so it can't be told from the person's own`,
		};
	}
	if (facts.author.trim() === "") {
		return {
			untold:
				"This change's host didn't say who wrote it, so it can't be told from the person's own",
		};
	}
	return same(facts.author, facts.signedIn) ? "own" : "another's";
}

/** What an act lacks where no line of the person's asks for it. */
const UNASKED =
	"no line the person typed in this session's window asks for this of it";

/**
 * Where a session takes an act no line was found for. Never to the
 * person's hands: Joel, 7 December, of an edit he had typed for and
 * was told was his "to do by hand": "How is this helping me at all?"
 */
const ELSEWHERE =
	"Where they asked for it somewhere this session can't see, say so to them, or put it to their steward as a question (mesh_send to: person), naming the change and the act.";

/** The most of a line of the person's a refusal says back. */
const NOT_MOST = 200;

/**
 * Whether a session may act on a change in the person's name beyond
 * its conversation: edit it, move it between draft and ready, close or
 * reopen it, run its checks again, ask reviewers, merge it, or move it
 * in a stack. On the person's own change, whatever the list says: Joel
 * gave the list for reviewing ("surma or christian in regards to [a
 * work project] should be reviewed automatically", 6 December), and a
 * merge or a close is a larger act than a review, so it is not read
 * wider than he said it. On any other, only where a line the person
 * typed asks for the act, which the caller tells (asked-acts.ts) and
 * passes here only where the newest such line says not to, or spoke of
 * one change and has gone on another, as `told`, so the refusal says
 * which line. A host that failed to say who is signed in
 * is asked again, since its next answer mends it. No refusal leaves
 * the act to the person's hands: each says no line of theirs was found
 * and where to take it.
 */
export function actingOn(
	facts: Whose,
	told?: { not: string } | { spent: string; on: string },
): Posting {
	const is = whose(facts);
	if (is === "own") return { may: true };
	if (told !== undefined && "spent" in told && is === "another's") {
		return {
			may: false,
			why: `${facts.author} wrote this change, and the line the person typed ("${told.spent.slice(0, NOT_MOST)}") spoke of one change and went on ${told.on}, so it isn't done to this one in their name. It goes once a line they type in this session's window names this change or speaks of several. ${ELSEWHERE}`,
		};
	}
	if (told !== undefined && "not" in told && is === "another's") {
		return {
			may: false,
			why: `${facts.author} wrote this change, and the person's newest line on this says not to ("${told.not.slice(0, NOT_MOST)}"), so it isn't done in their name. It goes once a line they type in this session's window says to.`,
		};
	}
	if (is === "another's") {
		return {
			may: false,
			why: `${facts.author} wrote this change, and ${UNASKED}, so it isn't done in their name. ${ELSEWHERE}`,
		};
	}
	return {
		may: false,
		why:
			facts.signedIn === undefined
				? `${is.untold}, and nothing is done to it here until it does, or a line the person types in this session's window asks for it.`
				: `${is.untold}, and ${UNASKED}, so nothing is done to it here. ${ELSEWHERE}`,
	};
}

/**
 * Whether a session may post in the person's name on the change these
 * facts are of, by the list the person keeps.
 */
export async function postingOn(
	facts: PostingFacts,
	listed: readonly ListedAuthor[],
): Promise<Posting> {
	const is = whose(facts);
	if (is === "own") return { may: true, own: true };
	if (is !== "another's") {
		return {
			may: false,
			why: `${is.untold}, and nothing is posted here. ${FOR_THE_PERSON}`,
			untold: is.untold,
		};
	}
	let short: keyof typeof SHORT | undefined;
	let touched: readonly string[] | undefined;
	let asked: boolean | undefined;
	for (const entry of listed) {
		if (!same(entry.author, facts.author)) continue;
		const here = entry.repos?.some((one) => isRepo(facts.repo, one));
		if (here === false) continue;
		if (entry.whenAsked && facts.asked !== undefined) {
			asked ??= await facts.asked();
			if (!asked) continue;
		}
		const folders = entry.paths;
		if (folders === undefined) return { may: true };
		touched ??= await facts.paths();
		const inside = (path: string) =>
			folders.some((folder) => within(path, folder));
		// A change that shows no paths can't be judged to stay inside.
		if (touched.length === 0) {
			short ??= "unjudged";
		} else if (touched.every(inside)) {
			return { may: true };
		} else {
			short = "strays";
		}
	}
	if (short) {
		// Its author is listed here, so the list is not what to mend.
		return {
			may: false,
			why: `${facts.author} wrote this change, and their entry in the list of authors whose changes are posted on (review.posting.authors) holds only for changes that stay inside its paths, ${SHORT[short]}, so nothing is posted here: no verdict, finding, reply or reaction. ${FOR_THE_PERSON}`,
		};
	}
	if (asked === false) {
		// Listed, and not asked: the list is not what to mend here either.
		return {
			may: false,
			why: `${facts.author} wrote this change, and their entry in the list of authors whose changes are posted on (review.posting.authors) holds only where the change's host says the person is asked to review it, which it doesn't say of this one, so nothing is posted here: no verdict, finding, reply or reaction. ${FOR_THE_PERSON}`,
		};
	}
	return {
		may: false,
		why: `${facts.author} wrote this change, which the list of authors whose changes are posted on in the person's name (review.posting.authors) doesn't cover, so nothing is posted here: no verdict, finding, reply or reaction. ${FOR_THE_PERSON}`,
	};
}
