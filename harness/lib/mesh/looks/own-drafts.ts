/**
 * Closing, as a quest is retired, the drafts its sessions proposed.
 *
 * A retired quest's drafts stood open on their hosts with nobody to
 * take them up: the seal named them and closed none (own-open.ts), and
 * the one retiring a quest is most often a session with no reason to
 * go back for them. On 16 December one account held 2,098 open
 * changes on one host, 1,675 of them drafts, and no branch of an open
 * change can be taken away by the upkeep that ends branches.
 *
 * So a retire closes them, and only what is the quest's alone to end.
 * A retire, never a conclude: a concluded quest's work landed, and a
 * change of its still open is one somebody may yet want. A draft,
 * never a change out of draft, which may wait on its reviewer. One
 * the quest's own record names (own-changes.ts) and the account signed
 * in to its host wrote, since every session opens its changes under
 * that account and a change another wrote is not the quest's. And one
 * nobody else reviewed or commented on, since a draft somebody spoke
 * on is no longer the quest's alone. That nothing else takes a draft
 * up is read, never taken as so: one that another live quest's record
 * keeps as open, or that an open change is stacked on, stays. Where a
 * host can't say any of these, the draft stays.
 *
 * What a retire would close is counted first ({@link ownDraftsRead}),
 * since a retire held for the person's word says the count where
 * they answer it. So where any change the quest proposed can't be
 * read, no count stands and none is closed.
 *
 * Nothing here fails a retire. A close its host refuses is said with
 * why, and the next is tried. Each draft closed is named, with what
 * opens it again, where the one retiring reads it and in the quest's
 * Journey. Its branch is left: `review_offer close` ends a branch
 * with the change, from a checkout of its repository, and a quest
 * being retired holds none it can count on.
 */

import { writeFileSync } from "node:fs";
import {
	type Change,
	type ChangeRef,
	type ReviewProvider,
	resolveReference,
} from "../../core/review/index.ts";
import { count } from "../../ui/count.ts";
import { proposedKey, questsKept, saidElsewhereBeside } from "./own-changes.ts";
import {
	keepStands,
	type OwnChange,
	ownChanges,
	standsOf,
} from "./own-landed.ts";

/** What is said on a draft as it is closed, for whoever reads it there. */
export const DRAFT_CLOSED_WHY =
	"Closing this draft: the work it was put up for was abandoned, and nothing else takes it up. Reopening it puts it back as it was.";

/** What a host says of a change that decides whether a retire closes it. */
export interface DraftRead {
	readonly state: Change["state"];
	readonly draft: boolean;
	/** The account that wrote it, as its host names accounts. */
	readonly author: string;
	/** The account signed in to its host, or none where it can't say. */
	readonly signedIn: string | undefined;
	/**
	 * The account behind each review, comment and remark on it, or none
	 * where its host can't list them.
	 */
	readonly voices: readonly string[] | undefined;
	/**
	 * Each open change whose base is its head, by its link, or none
	 * where its host can't list them.
	 */
	readonly stackedOn: readonly string[] | undefined;
	readonly base?: string;
	readonly head?: string;
	readonly title?: string;
	readonly mergeCommit?: string;
}

/** How the hosts of a quest's drafts are read and told to close one. */
export interface DraftHost {
	/** What its host says of `url`, or none where no host here reads it. */
	readonly read: (url: string) => Promise<DraftRead | undefined>;
	/** Close `url`, saying `why` on it. Throws where its host refuses. */
	readonly close: (url: string, why: string) => Promise<void>;
}

/** A change a retire did not close, and why. */
export interface DraftKept {
	readonly url: string;
	readonly why: string;
}

/** What became of the changes a retiring quest proposed that may be open. */
export interface DraftsEnded {
	/** The drafts closed. */
	readonly closed: readonly string[];
	/** That no retire had closed a draft from this machine before. */
	readonly first?: true;
	/** Those read as open and left so, each with why. */
	readonly left: readonly DraftKept[];
	/** Those that couldn't be read or closed, each with why. */
	readonly failed: readonly DraftKept[];
}

/** Why something failed, in a few words. */
function whyFailed(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** Whether two accounts are one, in any case, as hosts read their names. */
function sameAccount(one: string, other: string): boolean {
	return one.toLowerCase() === other.toLowerCase();
}

/** Why a change read as open is not this retire's to close, or none. */
function whyKept(read: DraftRead): string | undefined {
	if (!read.draft) return "it is out of draft, so it may wait on a reviewer";
	if (read.signedIn === undefined) {
		return "its host can't say which account is signed in";
	}
	const signedIn = read.signedIn;
	if (!sameAccount(read.author, signedIn)) {
		return `${read.author} wrote it, not the account signed in`;
	}
	if (read.voices === undefined) {
		return "its host can't say who reviewed it or commented on it";
	}
	const other = read.voices.find((voice) => !sameAccount(voice, signedIn));
	if (other !== undefined) return `${other} reviewed it or commented on it`;
	if (read.stackedOn === undefined) {
		return "its host can't say whether an open change is stacked on it";
	}
	const [above] = read.stackedOn;
	if (above !== undefined) return `${above} is stacked on it`;
	return undefined;
}

/** Whether a change may still be open: read as open, or never read. */
function mayBeOpen(change: OwnChange): boolean {
	return change.stands === undefined || change.stands.state === "open";
}

/**
 * The live quest other than `quest` whose record in `dir` keeps each
 * change as one that may be open, by the change's key. A quest is
 * live as `live` says, and one whose record can't be read throws,
 * since a change it may hold can't be said to be nobody's.
 */
function heldByOthers(
	dir: string,
	quest: string,
	live: (quest: string) => boolean,
): Map<string, string> {
	const others = new Set([
		...questsKept(dir),
		...questsKept(saidElsewhereBeside(dir)),
	]);
	const held = new Map<string, string>();
	for (const other of others) {
		if (other === quest || !live(other)) continue;
		for (const change of ownChanges(dir, other).filter(mayBeOpen)) {
			held.set(proposedKey(change.url), other);
		}
	}
	return held;
}

/** Keep how `change` stands as read at `now`, where it can be written. */
function kept(change: OwnChange, read: DraftRead, now: number): void {
	try {
		keepStands(change, standsOf(read, now));
	} catch {
		// Unwritable now: whoever asks of it next reads it afresh.
	}
}

/** A draft a retire may close, as its host read it. */
interface Closable {
	readonly change: OwnChange;
	readonly read: DraftRead;
}

/** What was read of the changes a retiring quest proposed that may be open. */
export interface OwnDraftsRead {
	/** The drafts that are the quest's alone to end. */
	readonly closable: readonly Closable[];
	/** Those read as open that stay so, each with why. */
	readonly left: readonly DraftKept[];
	/** Those that couldn't be read, each with why. */
	readonly failed: readonly DraftKept[];
}

/** Who is asked of a retiring quest's drafts, and when. */
export interface DraftsAsked {
	/** How the hosts are read and told to close. */
	readonly host: DraftHost;
	/** Whether a quest, by its id, is live: neither concluded nor retired. */
	readonly live: (quest: string) => boolean;
	/** When the ask began, in milliseconds. */
	readonly now: number;
}

/**
 * Read on its host each change kept as proposed under `quest` in
 * `dir` that may be open, and say which are drafts the quest alone
 * may end, as the header says. One its host reads as merged or
 * closed is kept as that and named nowhere. Nothing is closed, and it
 * never throws: a record that can't be read is said as not read.
 */
export async function ownDraftsRead(
	dir: string,
	quest: string,
	{ host, live, now }: DraftsAsked,
): Promise<OwnDraftsRead> {
	let may: OwnChange[];
	let others: Map<string, string>;
	try {
		may = ownChanges(dir, quest)
			.filter(mayBeOpen)
			.sort((a, b) => a.url.localeCompare(b.url, "en", { numeric: true }));
		others = may.length === 0 ? new Map() : heldByOthers(dir, quest, live);
	} catch {
		return {
			closable: [],
			left: [],
			failed: [{ url: "what it proposed", why: "its record can't be read" }],
		};
	}
	const closable: Closable[] = [];
	const left: DraftKept[] = [];
	const failed: DraftKept[] = [];
	for (const change of may) {
		try {
			const read = await host.read(change.url);
			if (read === undefined) {
				failed.push({ url: change.url, why: "no host here reads it" });
				continue;
			}
			if (read.state !== "open") {
				kept(change, read, now);
				continue;
			}
			const other = others.get(proposedKey(change.url));
			const why =
				whyKept(read) ??
				(other === undefined
					? undefined
					: `${other}, which is live, keeps it as its own too`);
			if (why === undefined) closable.push({ change, read });
			else left.push({ url: change.url, why });
		} catch (error) {
			failed.push({ url: change.url, why: whyFailed(error) });
		}
	}
	return { closable, left, failed };
}

/**
 * How many drafts a retire would close, as `read` has them: nothing
 * where a change the quest proposed couldn't be read, since then no
 * count stands and a retire closes none.
 */
export function draftsToClose(read: OwnDraftsRead): number | undefined {
	return read.failed.length > 0 ? undefined : read.closable.length;
}

/**
 * Whether a close made now is the first a retire made from the machine
 * that keeps `dir`, kept in a file beside it so it is said once: the
 * person's steward asked to be told of the first close on a real
 * host, with how the host reads it, before a second is made
 * (16 December).
 */
function firstClose(dir: string): boolean {
	try {
		writeFileSync(`${dir}-first-draft-closed`, "", { flag: "wx" });
		return true;
	} catch {
		// Kept already, or unwritable: said before, or by nobody.
		return false;
	}
}

/** Why a draft that could close stays where another change wasn't read. */
const NO_COUNT =
	"not all it proposed could be read, so how many would close is not known";

/**
 * Close each draft kept as proposed under `quest` in `dir` that is the
 * quest's alone to end ({@link ownDraftsRead}), and keep that it is
 * closed. Where any change it proposed couldn't be read, none is
 * closed. It never throws: a close its host refuses is said, and the
 * next is tried.
 */
export async function endOwnDrafts(
	dir: string,
	quest: string,
	asked: DraftsAsked,
): Promise<DraftsEnded> {
	const read = await ownDraftsRead(dir, quest, asked);
	if (draftsToClose(read) === undefined) {
		return {
			closed: [],
			left: [
				...read.left,
				...read.closable.map((one) => ({ url: one.change.url, why: NO_COUNT })),
			],
			failed: read.failed,
		};
	}
	const closed: string[] = [];
	const failed: DraftKept[] = [];
	for (const { change, read: draft } of read.closable) {
		try {
			await asked.host.close(change.url, DRAFT_CLOSED_WHY);
			kept(change, { ...draft, state: "closed" }, asked.now);
			closed.push(change.url);
		} catch (error) {
			failed.push({ url: change.url, why: whyFailed(error) });
		}
	}
	return {
		closed,
		left: read.left,
		failed,
		...(closed.length > 0 && firstClose(dir) ? { first: true as const } : {}),
	};
}

/** What the session that made a machine's first close is told to do. */
const FIRST_CLOSE_SAID =
	"It is the first draft a regress closed from this machine: before another hypha is regressed, send the person's steward (mesh_send, to person) its link and how its host reads it now.";

/** What ends a change a retire left, said once after those it names. */
const CLOSE_THE_REST =
	"Close what is abandoned with review_offer close, which ends its branch too.";

/** Each change with why, in one run of words. */
function withWhy(kept: readonly DraftKept[]): string {
	return kept.map((one) => `${one.url} (${one.why})`).join("; ");
}

/**
 * What a retire says of the drafts it closed, the changes it left open
 * and those it couldn't close: every one named, since a close is said
 * in the person's name, and nothing where there was none of any.
 */
export function draftsEndedSaid(ended: DraftsEnded): string | undefined {
	const said: string[] = [];
	if (ended.closed.length > 0) {
		said.push(
			`Closed ${count(ended.closed.length, "draft")} it proposed, since nothing takes an abandoned hypha's draft up: ${ended.closed.join(", ")}. review_offer reopen with its link opens one again.`,
		);
		if (ended.first) said.push(FIRST_CLOSE_SAID);
	}
	if (ended.left.length > 0) {
		said.push(
			`Left open ${count(ended.left.length, "change")} it proposed: ${withWhy(ended.left)}.`,
		);
	}
	if (ended.failed.length > 0) {
		said.push(
			`Couldn't close ${ended.failed.length}: ${withWhy(ended.failed)}.`,
		);
	}
	if (ended.left.length + ended.failed.length > 0) said.push(CLOSE_THE_REST);
	return said.length === 0 ? undefined : said.join(" ");
}

/** What `asked` settles as, or a refusal once `patienceMs` have passed. */
function within<T>(asked: Promise<T>, patienceMs: number): Promise<T> {
	const late = new Promise<never>((_, refuse) => {
		setTimeout(
			() => refuse(new Error("its host gave no answer in time")),
			patienceMs,
		).unref();
	});
	return Promise.race([asked, late]);
}

/** The account behind each review, comment and remark on `change`, where listed. */
async function voicesOn(
	provider: ReviewProvider,
	change: ChangeRef,
): Promise<string[] | undefined> {
	const said = provider.conversation;
	if (said === undefined) return undefined;
	const [reviews, threads, messages] = await Promise.all([
		said.reviews(change),
		said.threads(change),
		said.messages(change),
	]);
	return [
		...reviews.map((one) => one.author.id),
		...threads.flatMap((one) => one.comments.map((each) => each.author.id)),
		...messages.map((one) => one.author.id),
	];
}

/** What the provider that claims `url` says of it, or none where none does. */
async function readDraft(url: string): Promise<DraftRead | undefined> {
	const found = resolveReference(url);
	if (!found.resolved || !found.provider.changes) return undefined;
	const { provider, change } = found;
	const changes = found.provider.changes;
	const read = await changes.fetch(change);
	const [signedIn, voices, above] = await Promise.all([
		provider.conversation?.viewer?.(change.repo),
		voicesOn(provider, change),
		// With no head named, every open change would read as stacked on it.
		read.head === ""
			? undefined
			: changes.list?.(change.repo, { state: "open", base: read.head }),
	]);
	return {
		state: read.state,
		draft: read.draft,
		author: read.author.id,
		signedIn: signedIn?.id,
		voices,
		stackedOn: above?.map((one) => one.url ?? one.ref.label),
		base: read.base,
		head: read.head,
		title: read.title,
		...(read.mergeCommit === undefined
			? {}
			: { mergeCommit: read.mergeCommit }),
	};
}

/**
 * The hosts as the review providers reach them, each read and each
 * close given `patienceMs`: a host slower than that is said as having
 * given no answer, and its draft stays.
 */
export function draftHost(patienceMs: number): DraftHost {
	return {
		read: (url) => within(readDraft(url), patienceMs),
		close: async (url, why) => {
			const found = resolveReference(url);
			if (!found.resolved || !found.provider.authoring) {
				throw new Error("no host here closes it");
			}
			await within(
				found.provider.authoring.close(found.change, why),
				patienceMs,
			);
		},
	};
}
