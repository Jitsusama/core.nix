/**
 * A review kept for the person's own machine, asked of it as a
 * background job until that machine posts it or refuses it for cause.
 *
 * A publish on a change whose host refuses this machine sends the
 * review to the person's own machine (`tools/draft-at-home.ts`). That
 * machine is not always there to take it: it may be out of reach, its
 * node on an older build, or posting for another. On 18 December a
 * session was refused six times so, told to publish again in a few
 * minutes, and kept nothing. So the publish writes the review down
 * first (`lib/core/review/posting/home/kept.ts`), and where its first
 * round of asking began nothing it answers that the review is kept
 * and hands the asking to the job host: the call returns, and how the
 * review ended arrives as a message of its own, the moment it does.
 *
 * What outlasts the call is the book, not this process. A session
 * that starts again takes up each review it kept, a move within the
 * machine or to another carries the review whole in the session's
 * log, and one that ends its job by hand has the review set aside
 * where its words can still be read. A start takes up only what the
 * session's own log says it kept, by the file's id and a digest of
 * its words, since the book is a folder any process of the account
 * can write and a file there says nothing of who laid it. A session that never starts
 * again leaves its review in the book, asked by nobody: what holds an
 * ask past its session is its machine's node, which this hands to
 * where the node takes one.
 */

import { randomBytes } from "node:crypto";
import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	HomePostRefused,
	type PostsHome,
	postingHome,
	strictRefusal,
} from "../../lib/core/review/posting/home/asked.ts";
import {
	endsKept,
	type KeptBook,
	type KeptEnded,
	type KeptPost,
	keptBook,
	keptDigest,
	keptFrom,
	keptUntilEnded,
	keptWritten,
} from "../../lib/core/review/posting/home/kept.ts";
import type {
	HomeDraft,
	HomePosted,
} from "../../lib/core/review/posting/home/wire.ts";
import {
	keepPosted,
	type Posted,
} from "../../lib/core/review/posting/posted.ts";
import { processGlobal } from "../../lib/internal/process/process-global.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { SANDBOX_VARIABLE } from "../../lib/internal/sandbox/sandbox.ts";
import { homeRoad } from "../../lib/internal/web/home.ts";
import {
	type CarriedWork,
	findJobHost,
	type Job,
	type JobCarry,
	jobStopOf,
} from "../../lib/jobs/index.ts";
import { type Taking, takesUpCarried } from "../../lib/jobs/take-up.ts";
import type { Says } from "./tools/draft-approved.ts";
import { sayPosted } from "./tools/posted-said.ts";

/** The kind a kept review is written down as when its session moves. */
export const KEPT_WORK = "review-home-kept";

/** What keeping reviews for the person's own machine needs here. */
export interface KeepingHome {
	readonly bus: EventBus;
	readonly book: KeptBook;
	/** One round of asking that machine (`asked.ts`). */
	readonly posts: PostsHome;
	/** The session that asks, by its id. */
	readonly session: string;
	/**
	 * Write in the session's own log that it kept `post`.
	 *
	 * @throws Where the log can't be written, and nothing is kept then.
	 */
	notes(post: KeptPost): void;
	/** Whether the session's own log says it kept `post`, words and all. */
	noted(post: KeptPost): boolean;
	/** Told of a review that machine posted, to write it down as posted. */
	landed(post: KeptPost, posted: HomePosted): void;
	/** Wait between rounds; a test's waits as its case says. */
	readonly pause?: (ms: number, signal?: AbortSignal) => Promise<void>;
	readonly id?: () => string;
	readonly now?: () => number;
}

/** What became of a review at its publish. */
export type Sent =
	/** The person's own machine posted it at the first round. */
	| { readonly posted: HomePosted }
	/** Nothing began there yet: it is kept, and a job asks on. */
	| {
			readonly kept: KeptPost;
			/** How the first round ended. */
			readonly waits: HomePostRefused;
			/** The file the review is kept in. */
			readonly file: string;
	  };

/**
 * The reviews a keeper in this process is asking for, by id, each
 * with the mark of the keeper that asks. For the whole process, not
 * this load of the code: a reload leaves a keeper asking under the
 * job it has and loads this again beside it, and the start that
 * follows must not ask for the same review a second time.
 */
const asking = processGlobal(
	"pi:review:kept-home:asking:v1",
	() => new Map<string, object>(),
);

/** What a refusal quotes of another machine's line, where it quotes one. */
function quoted(why: HomePostRefused): string | undefined {
	return /"([^"]+)"/.exec(why.message)?.[1];
}

/** Why a kept review still waits, in a few words and that machine's own. */
function waitsSaid(why: HomePostRefused): string {
	const cause =
		why.kind === "busy"
			? "that machine was posting for others"
			: why.kind === "node"
				? "its node began no post there"
				: why.kind === "old"
					? "what that machine read of the person's say was too old to post by"
					: why.kind === "cut"
						? "its answer was cut on the way, so whether it posted is not yet known"
						: "that machine could not post it";
	const line = quoted(why);
	return line === undefined ? cause : `${cause}: "${line}"`;
}

/** What a publish answers of a review that is kept and not yet posted. */
export function keptSaid(sent: Extract<Sent, { kept: KeptPost }>): string {
	return `The review of ${sent.kept.change} is kept, not yet posted: ${waitsSaid(sent.waits)}. It is asked of the person's own machine again, for as long as this session lives, until that machine posts it or its judge refuses it for cause, and this session is told the moment it ends. Do not publish it again, and send it to nobody: it left the draft and is kept at ${sent.file}. Carry on with other work. To take it back, stop its job with the jobs tool.`;
}

/** What is said of where a review's words are once it is asked no more. */
function wordsAt(aside: string | undefined): string {
	return aside === undefined
		? "The review left the draft when it was kept, and its file could not be set aside."
		: `The review left the draft when it was kept: it is at ${aside} as it was sent, its verdict, summary and line remarks, so draft it again from there where it should still go.`;
}

/** How a kept review moves with its session, and how that stops it here. */
function carryOf(post: KeptPost, handed: () => void): JobCarry {
	// Whole, since another machine holds no book of this one's.
	const work = (): CarriedWork => ({
		kind: KEPT_WORK,
		post: JSON.parse(keptWritten(post)),
	});
	return { what: work, anywhere: work, handed };
}

/** A kept review's keeper, before it has a job to run under. */
interface Keeper {
	readonly carry: JobCarry;
	waitsOn(): string | undefined;
	/** Ask under `job` until the review ends, and say how it did. */
	start(job: Job): void;
}

/**
 * The keeper of `post`: it asks the person's own machine until the
 * review ends, having waited out `first`, the round its publish
 * asked, and says how it ended as its job's result.
 */
function keeperOf(
	post: KeptPost,
	here: KeepingHome,
	first?: HomePostRefused,
): Keeper {
	let waits = first;
	const handed = new AbortController();
	const ended = (job: Job, how: KeptEnded) => {
		if ("posted" in how) {
			here.book.drop(post.id);
			try {
				here.landed(post, how.posted);
			} catch {
				// Written down or not, it is posted, and the job says so.
			}
			const page = how.posted.url ?? post.page;
			job.finish({
				summary: `The person's own machine posted the review of ${post.change} that was kept: ${page}`,
			});
			return;
		}
		if ("stands" in how) {
			here.book.drop(post.id);
			job.finish({
				summary: `The review of ${post.change} that was kept stands on the pull: its answer was cut on the way, and asked again the person's own machine said this road had posted a review of the pull at that head. Read the pull's reviews to see it (${post.page}).`,
			});
			return;
		}
		const why =
			how.refused.kind === "failed"
				? // Its own words say to publish again, which was done for it.
					`The person's own machine could not post the review of ${post.change} that was kept, and said so in the same words each time it was asked: "${quoted(how.refused) ?? how.refused.message}". Nothing was posted. Send the person's steward the pull, the verdict and the review word for word (mesh_send to: person), so it is posted from a machine the host answers. Ask the person for no word and lay no row for it.`
				: how.refused.message;
		job.finish({
			summary: `${why} ${wordsAt(here.book.aside(post.id))}`,
			failed: true,
		});
	};
	const stopped = (job: Job, error: unknown) => {
		// Handed on by a move: the process it lands in asks on.
		if (handed.signal.aborted) return;
		const stop = jobStopOf(job.signal);
		// The session ended: its next start takes the review up.
		if (stop === "session") return;
		if (stop !== undefined) {
			job.finish({
				summary: `The review of ${post.change} is asked of the person's own machine no more. Nothing was posted. ${wordsAt(here.book.aside(post.id))}`,
			});
			return;
		}
		const why = error instanceof Error ? error.message : String(error);
		job.finish({
			summary: `The review of ${post.change} is still kept, and this session stopped asking the person's own machine for it: ${why}. It is asked again when this session starts again; nothing was posted yet.`,
			failed: true,
		});
	};
	return {
		carry: carryOf(post, () => handed.abort()),
		waitsOn: () =>
			waits === undefined
				? undefined
				: `waits on the person's own machine to post it (${waitsSaid(waits)})`,
		start: (job) => {
			const mark = {};
			const letGo = () => {
				if (asking.get(post.id) === mark) asking.delete(post.id);
			};
			asking.set(post.id, mark);
			// At once as it is stopped, not as its last ask ends: the start
			// that follows a session's end takes the review up in the same
			// tick, while an ask of the old keeper's may still be on its way.
			job.signal.addEventListener("abort", letGo, { once: true });
			handed.signal.addEventListener("abort", letGo, { once: true });
			keptUntilEnded(
				post,
				here.posts,
				{
					...(here.pause === undefined ? {} : { pause: here.pause }),
					waits: (why) => {
						waits = why;
					},
				},
				{
					signal: AbortSignal.any([job.signal, handed.signal]),
					...(first === undefined ? {} : { first }),
				},
			)
				.then(
					(how) => ended(job, how),
					(error: unknown) => stopped(job, error),
				)
				.finally(letGo);
		},
	};
}

/** Start `post`'s keeper under a job of the host on `here`'s bus, if one is there. */
function hosted(
	post: KeptPost,
	here: KeepingHome,
	first?: HomePostRefused,
): boolean {
	const host = findJobHost(here.bus);
	if (host === undefined) return false;
	const keeper = keeperOf(post, here, first);
	keeper.start(
		host.start({
			kind: "review",
			label: `the review of ${post.change}, kept until the person's own machine posts it`,
			carry: keeper.carry,
			waitsOn: keeper.waitsOn,
		}),
	);
	return true;
}

/**
 * How a publish sends a review to the person's own machine from
 * `here`: kept first, asked one round, and where nothing began there,
 * left with a job that asks on.
 *
 * @throws {HomePostRefused} Where that machine's judge ended it at
 *   the first round, or nothing here can hold a job for it: as an ask
 *   that keeps nothing is refused.
 */
export function keepsHome(
	here: KeepingHome,
): (
	page: string,
	change: string,
	draft: HomeDraft,
	signal?: AbortSignal,
) => Promise<Sent> {
	return async (page, change, draft, signal) => {
		const post: KeptPost = {
			id: here.id?.() ?? randomBytes(8).toString("hex"),
			session: here.session,
			page,
			change,
			draft,
			kept: (here.now ?? Date.now)(),
		};
		// A session that can't say which it is could never take it up again.
		let held = post.session !== "";
		try {
			if (held) {
				// The log first: a file its log does not name is taken up by
				// no start, and a line naming no file costs nothing.
				here.notes(post);
				here.book.keep(post);
			}
		} catch {
			// A log or a book that can't be written keeps nothing: asked
			// as before.
			held = false;
		}
		try {
			const posted = await here.posts(page, draft, signal);
			here.book.drop(post.id);
			return { posted };
		} catch (error) {
			const kept =
				held &&
				error instanceof HomePostRefused &&
				!endsKept(error) &&
				hosted(post, here, error);
			if (!kept) {
				here.book.drop(post.id);
				throw error;
			}
			return { kept: post, waits: error, file: here.book.file(post.id) };
		}
	};
}

/**
 * Take up each review the session of `here` kept that nothing in
 * this process is asking for: how many were taken up.
 *
 * A file under the session's name that its own log does not say it
 * kept, or whose words are not those kept, is left where it lies:
 * any process of the account can write the book, and a review asked
 * for in this session's standing is one this session wrote.
 */
export function resumeKept(here: KeepingHome): number {
	let taken = 0;
	for (const post of here.book.held()) {
		if (post.session !== here.session || asking.has(post.id)) continue;
		if (!here.noted(post)) continue;
		if (hosted(post, here)) taken += 1;
	}
	return taken;
}

/**
 * How a kept review a move carried is asked on `here`, or nothing
 * where `work` holds none whole or it is asked for here already.
 */
export function takeUpKept(
	work: CarriedWork,
	here: KeepingHome,
): Taking | undefined {
	if (work.kind !== KEPT_WORK) return undefined;
	const carried = keptFrom(JSON.stringify(work.post));
	if (carried === undefined || asking.has(carried.id)) return undefined;
	// Kept for the session that asks on, which its next start reads by.
	const post: KeptPost =
		here.session === "" ? carried : { ...carried, session: here.session };
	const keeper = keeperOf(post, here);
	return {
		carry: keeper.carry,
		start: (job) => {
			try {
				// This machine's book may hold none of it: it came in a log.
				here.book.keep(post);
			} catch {
				// Asked on all the same; only a start after this one loses it.
			}
			keeper.start(job);
		},
	};
}

/**
 * How this session asks the person's own machine to post, by its
 * node: never from a strict session, which asks its node for no act.
 */
export function postsHome(env: NodeJS.ProcessEnv = process.env): PostsHome {
	const asks = postingHome(homeRoad(env));
	return async (page, draft, signal) => {
		if (env[SANDBOX_VARIABLE]?.trim() === "strict") throw strictRefusal(page);
		return asks(page, draft, signal);
	};
}

/** The session-log entry a kept review is noted under. */
export const KEPT_ENTRY = "review-kept-for-home";

/** Whether `entry` of a session's log notes the review `id` under `digest`. */
function notes(entry: unknown, id: string, digest: string): boolean {
	return (
		isRecord(entry) &&
		entry.type === "custom" &&
		entry.customType === KEPT_ENTRY &&
		isRecord(entry.data) &&
		entry.data.id === id &&
		entry.data.digest === digest
	);
}

/** What a keeper reads of the session it keeps for. */
type SessionOf = Pick<
	ExtensionContext["sessionManager"],
	"getSessionId" | "getEntries"
>;

/**
 * Keeping in this process for the session `session` names as it is
 * asked, by one round of asking, `posts`: the machine's own book, and
 * a review that lands written down as any post in the person's name
 * is and said as a landing.
 */
export function keepingFor(
	pi: Says,
	session: () => SessionOf | undefined,
	posts: PostsHome = postsHome(),
): KeepingHome {
	return {
		bus: pi.events,
		book: keptBook(),
		posts,
		get session() {
			try {
				return session()?.getSessionId() ?? "";
			} catch {
				// The session it was made in was replaced: it names none.
				return "";
			}
		},
		notes: (post) =>
			pi.appendEntry(KEPT_ENTRY, { id: post.id, digest: keptDigest(post) }),
		noted: (post) => {
			const digest = keptDigest(post);
			try {
				return (session()?.getEntries() ?? []).some((entry) =>
					notes(entry, post.id, digest),
				);
			} catch {
				// A log that can't be read says nothing was kept.
				return false;
			}
		},
		landed: (post, posted) => {
			const said: Posted = {
				change: post.change,
				landed: 1,
				on: posted.on,
				author: posted.author,
				url: post.page,
				what: "review",
				verdict: post.draft.verdict,
			};
			keepPosted(post.session, said);
			sayPosted(pi, session()?.getEntries() ?? [], said);
		},
	};
}

/**
 * Keep reviews for the conversation `pi` is of, called once as the
 * extension loads: each one a move carries into it is asked on here,
 * and what is returned takes up, as a session of it starts, what
 * that session kept and nothing asks for, saying how many.
 *
 * The job host is job-workflow's, which loads before this extension
 * and opens its host as the session starts, so one is there by then;
 * where none is, the reviews stay kept until a start that finds one.
 */
export function keepsKept(pi: Says): (session: SessionOf) => number {
	let started: SessionOf | undefined;
	const here = keepingFor(pi, () => started);
	takesUpCarried(pi.events, KEPT_WORK, (work) => takeUpKept(work, here));
	return (session) => {
		started = session;
		return resumeKept(here);
	};
}
