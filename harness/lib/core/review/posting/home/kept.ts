/**
 * A review sent to the person's own machine, kept until that machine
 * posts it or refuses it for cause.
 *
 * `asked.ts` asks that machine a few times and then says it was busy.
 * On 18 December a session asked six times, 20 s apart, was refused
 * each time by a node on an older build, kept nothing and gave up, so
 * two reviews the person had asked for were posted by another
 * session's hand. So a review is written down here before anything is
 * asked of that machine, and asked again for as long as nothing began
 * there: it was busy, its node began no post, its answer was cut, or
 * it could not post. What ends it without a post is that machine's
 * judge alone, which says why.
 *
 * The book is this machine's, a file a review under the review state
 * folder, so a session that starts again takes up what it kept. It is
 * no record of what was posted (`../posted.ts` is), and holds the
 * review's own words, so it is kept from other accounts as a
 * session's log is. A file is read whole or not at all, as the
 * program at the person's own machine reads a draft (`wire.ts`).
 */

import { createHash } from "node:crypto";
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { setTimeout as waited } from "node:timers/promises";
import { stateDir } from "../../../../internal/paths.ts";
import { isRecord } from "../../../../internal/record.ts";
import { HomePostRefused, type PostsHome } from "./asked.ts";
import {
	draftFrom,
	draftWritten,
	type HomeDraft,
	type HomePosted,
} from "./wire.ts";

/** How long a kept review waits where that machine may take it any second. */
export const KEPT_SOON_MS = 20_000;

/** How long a kept review waits where only that machine's keeper mends it. */
export const KEPT_LATER_MS = 120_000;

/** How many times running that machine may fail in the same words. */
export const FAILED_SAME_MOST = 3;

/** A kept review's id: sixteen small hex letters. */
const ID = /^[0-9a-f]{16}$/;

/** A pull's page, as the act's row at that machine takes one. */
const PULL_PAGE = /^https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/pull\/[1-9]\d*$/;

/** The most of a session's id or a change's label a file may hold. */
const NAME_MOST = 300;

/** One review kept for the person's own machine. */
export interface KeptPost {
	/** Its name in the book. */
	readonly id: string;
	/** The session that asked, which is told how it ends. */
	readonly session: string;
	/** The pull's page, the act's one word. */
	readonly page: string;
	/** The change by its label, as the session is told of it. */
	readonly change: string;
	/** The review as it crosses. */
	readonly draft: HomeDraft;
	/** When it was kept, in milliseconds since the epoch. */
	readonly kept: number;
}

/** This machine's book of reviews kept for the person's own. */
export interface KeptBook {
	/**
	 * Write `post` down.
	 *
	 * @throws Where it can't be written, so nothing is asked unkept.
	 */
	keep(post: KeptPost): void;
	/** Every review held, oldest first; a file in no shape is left out. */
	held(): readonly KeptPost[];
	/** Hold the review named `id` no longer: it was posted. */
	drop(id: string): void;
	/**
	 * Set the review named `id` aside, where it is asked no more and a
	 * session still reads its words: the file it now is, or nothing
	 * where it could not be moved.
	 */
	aside(id: string): string | undefined;
	/** The file the review named `id` is kept in. */
	file(id: string): string;
}

/** Where this machine keeps the reviews it sends to the person's own. */
export function keptDir(): string {
	return join(stateDir("review"), "to-home");
}

/** A name short enough to keep, of no control character. */
function isName(value: unknown): value is string {
	return (
		typeof value === "string" &&
		value !== "" &&
		value.length <= NAME_MOST &&
		!/\p{Cc}/u.test(value)
	);
}

/** The kept review `text` holds, or nothing where it holds none whole. */
export function keptFrom(text: string): KeptPost | undefined {
	let value: unknown;
	try {
		value = JSON.parse(text);
	} catch {
		// Cut short, or no JSON at all: no review.
		return undefined;
	}
	if (!isRecord(value)) return undefined;
	const keys = ["id", "session", "page", "change", "draft", "kept"];
	if (Object.keys(value).some((key) => !keys.includes(key))) return undefined;
	const { id, session, page, change, kept } = value;
	if (typeof id !== "string" || !ID.test(id)) return undefined;
	if (!isName(session) || !isName(change)) return undefined;
	if (typeof page !== "string" || !PULL_PAGE.test(page)) return undefined;
	if (typeof kept !== "number" || !Number.isFinite(kept)) return undefined;
	const draft = draftFrom(JSON.stringify(value.draft));
	if ("unread" in draft) return undefined;
	return { id, session, page, change, draft, kept };
}

/** `post` as its file holds it. */
export function keptWritten(post: KeptPost): string {
	return JSON.stringify({
		id: post.id,
		session: post.session,
		page: post.page,
		change: post.change,
		draft: JSON.parse(draftWritten(post.draft)),
		kept: post.kept,
	});
}

/**
 * What a session writes in its own log of a review it kept: a digest
 * of the pull it goes on and its words as they cross. The book is a
 * folder any process of the account can write, so a file there under
 * a session's name is taken as that session's only where its own log
 * holds the file's id with this digest.
 */
export function keptDigest(post: Pick<KeptPost, "page" | "draft">): string {
	return createHash("sha256")
		.update(JSON.stringify([post.page, draftWritten(post.draft)]))
		.digest("hex");
}

/** The book kept in the folder `dir`, made by the write that first needs it. */
export function keptBook(dir: string = keptDir()): KeptBook {
	const file = (id: string) => join(dir, `${id}.json`);
	return {
		file,
		keep: (post) => {
			mkdirSync(dir, { recursive: true, mode: 0o700 });
			// Whole or absent: a reader never meets half a review.
			const partial = join(dir, `.${post.id}.partial`);
			writeFileSync(partial, keptWritten(post), { mode: 0o600 });
			renameSync(partial, file(post.id));
		},
		held: () => {
			let names: string[];
			try {
				names = readdirSync(dir);
			} catch {
				// No folder yet: nothing was ever kept here.
				return [];
			}
			const posts: KeptPost[] = [];
			for (const name of names) {
				if (!name.endsWith(".json")) continue;
				let text: string;
				try {
					text = readFileSync(join(dir, name), "utf8");
				} catch {
					// Gone since it was listed, or the folder set aside: not held.
					continue;
				}
				const post = keptFrom(text);
				if (post !== undefined && name === `${post.id}.json`) posts.push(post);
			}
			return posts.sort(
				(a, b) => a.kept - b.kept || a.id.localeCompare(b.id, "en"),
			);
		},
		drop: (id) => rmSync(file(id), { force: true }),
		aside: (id) => {
			const ended = join(dir, "ended");
			try {
				mkdirSync(ended, { recursive: true, mode: 0o700 });
				renameSync(file(id), join(ended, `${id}.json`));
			} catch {
				// Already gone, or the folder can't be made: nothing to name.
				return undefined;
			}
			return join(ended, `${id}.json`);
		},
	};
}

/** How a kept review ended. */
export type KeptEnded =
	/** The person's own machine posted it. */
	| { readonly posted: HomePosted }
	/**
	 * Its answer was cut once, and that machine then said this road
	 * had posted a review of the pull at this head: it stands there.
	 */
	| { readonly stands: true }
	/** That machine's judge refused it, or it could not post it. */
	| { readonly refused: HomePostRefused };

/** What keeping one review needs of its keeper. */
export interface Keeping {
	/** Wait `ms`; a test's keeper waits no time. */
	pause?(ms: number, signal?: AbortSignal): Promise<void>;
	/** Told why it waits, once for each cause in each words. */
	waits?(why: HomePostRefused): void;
}

/** Where a kept review is asked from. */
export interface KeptFrom {
	readonly signal?: AbortSignal;
	/** How the round its publish already asked ended, waited out first. */
	readonly first?: HomePostRefused;
}

/**
 * Whether `why` ends a kept review at once: said by that machine's
 * judge, or of this session's own standing, which asking again never
 * mends.
 */
export function endsKept(why: HomePostRefused): boolean {
	return (
		why.kind !== "busy" &&
		why.kind !== "node" &&
		why.kind !== "old" &&
		why.kind !== "cut" &&
		why.kind !== "failed"
	);
}

/**
 * Ask `posts`, a round of asking the person's own machine, for the
 * review `post` until it ends: posted there, or refused there for
 * cause. A round that ends with nothing begun is waited out and asked
 * again, however many there are.
 *
 * @throws What `posts` throws that is no refusal of that machine's,
 *   and what stops the wait, as its signal firing does.
 */
export async function keptUntilEnded(
	post: Pick<KeptPost, "page" | "draft">,
	posts: PostsHome,
	keeping: Keeping = {},
	from: KeptFrom = {},
): Promise<KeptEnded> {
	const pause =
		keeping.pause ?? ((ms, signal) => waited(ms, undefined, { signal }));
	let why = from.first;
	let cut = false;
	let failed = { said: "", times: 0 };
	let told = "";
	for (;;) {
		if (why !== undefined) {
			// Asked twice, that machine writes nothing twice: "again" after
			// an answer that was cut says the first ask posted it.
			if (why.kind === "again" && cut) return { stands: true };
			if (endsKept(why)) return { refused: why };
			cut ||= why.kind === "cut";
			failed =
				why.kind !== "failed"
					? { said: "", times: 0 }
					: {
							said: why.message,
							times: failed.said === why.message ? failed.times + 1 : 1,
						};
			if (failed.times >= FAILED_SAME_MOST) return { refused: why };
			const says = `${why.kind}: ${why.message}`;
			if (says !== told) {
				told = says;
				keeping.waits?.(why);
			}
			const soon = why.kind !== "node" && why.kind !== "failed";
			await pause(soon ? KEPT_SOON_MS : KEPT_LATER_MS, from.signal);
		}
		try {
			return { posted: await posts(post.page, post.draft, from.signal) };
		} catch (error) {
			if (!(error instanceof HomePostRefused)) throw error;
			why = error;
		}
	}
}
