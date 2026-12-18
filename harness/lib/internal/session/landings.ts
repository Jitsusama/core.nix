/**
 * What a session has landed, said on the bus and kept in its presence.
 *
 * On 2026-10-31 the mesh carried 3,815 messages, 2,795 of them fyis,
 * and at least 781 fyis named a landing, a round or a check passing:
 * status that a plan or a pull request already held, sent up to an
 * orchestrator by hand. The society model (RSCH-20261015-ZYJ3Z3) says
 * status belongs in the work, as marks others read, not in messages.
 * So what a session lands (a change merged, a plan item ticked) is said
 * here as it lands, the mesh keeps the newest few in the session's
 * presence for an orchestrator or the launcher to read, and an fyi to
 * an orchestrator that only names one of them reaches it as a glance.
 *
 * A landing is one of a few short lines: when, what landed by
 * reference (`agentic-harness.pi#920`, `PLAN-20261030-QMUYBH#14`), what
 * it is in a line, and what it means to the session's person, when
 * somebody says. mycelium carries the field whole and names it in its
 * own sessions answer, so it says nothing of pi.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";
import { saysNothing } from "./landing-line.ts";
import { wrongSaid } from "./landing-wrong.ts";
import { isSaidNoticeKind, type SaidNoticeKind } from "./notice-kind.ts";
import { rehearsalHere } from "./rehearsal.ts";
import { oneLine } from "./wants.ts";

/** Said on the bus when something lands. */
export const SESSION_LANDED = "session:landed:v1";

/** Said on the bus, with the ref, when something said landed is taken back. */
export const SESSION_UNLANDED = "session:unlanded:v1";

/** How many landings a presence keeps, newest first. */
export const MOST_LANDINGS = 5;

/** How long a landing stays in a presence. */
export const LANDINGS_FOR_MS = 24 * 60 * 60 * 1000;

/** Something a session landed. */
export interface Landing {
	/** When it landed, as an ISO time. */
	readonly at: string;
	/** What landed, by reference: a change as `repo#number`, a plan item as `DOC#n`. */
	readonly ref: string;
	/** What it is, in one plain line. */
	readonly what: string;
	/** What it means to the session's person, in one line, when said. */
	readonly person?: string;
	/**
	 * That its merge said the one word for a change that alters
	 * nothing the person meets (landing-line.ts), so no `person` is
	 * kept. A merge that gave no line at all carries neither, and the
	 * two were read alike: the note to a repository's network
	 * (extensions/mesh-workflow/landing-notes.ts) said nothing for the
	 * person of either, and a count of merges that gave them nothing
	 * read both as merges nobody had spoken for (B619F2B9, 16 December
	 * 2026). The note says it by this mark; the person's list, which
	 * reads `person`, still shows no line.
	 */
	readonly nothingForPerson?: true;
	/**
	 * Which of the person's kinds of notice its session says it is
	 * (notice-kind.ts). None on a landing its session marked nothing
	 * on, which a reader takes as no reaction, and on an approval or a
	 * post, which no session marks. A landing is a fact and its mark is
	 * not, so one whose mark this version doesn't know is still a
	 * landing, heard as unmarked ({@link onLanded}).
	 */
	readonly noticeKind?: SaidNoticeKind;
	/**
	 * What undoes a merged change, in one line, when it could be told:
	 * the command to type, or words where no one command is sure to be
	 * right (landing-undo.ts), or the session's own words where a
	 * revert is not the whole of it. A session merges what it can undo
	 * without asking, so its person is told this after, with the rest.
	 */
	readonly undo?: string;
	/**
	 * What its merge said is known wrong with it, in one line, or the
	 * one word that says nothing is (landing-wrong.ts). The mesh's note
	 * of the landing says it to the repository's network, in place of
	 * a line its writer wrote by hand. None on a landing whose road
	 * asked for none: a queue's note written before it was asked, a
	 * keeper's loop, or a merge the harness found.
	 */
	readonly wrong?: string;
	/**
	 * That nobody who merged it said it landed: the harness found the
	 * change on trunk by reading its host and says the landing itself
	 * (lib/mesh/looks/untold.ts). It then carries no word of what
	 * changes for the person, since no session gave one, and a count
	 * of these is a count of merges made by a road that tells nothing.
	 */
	readonly untold?: true;
	/**
	 * That an untold landing was merged in the shell after `review_offer
	 * merge` failed of it (merge-faults.ts): the tool's fault, counted
	 * apart from a session taking a road that tells nothing.
	 */
	readonly byFault?: true;
	/**
	 * That an untold landing was merged by a keeper's loop, with no
	 * line of its writer's this machine may show (handed-landing.ts):
	 * the merge was taken out of the writer's hands, so it is counted
	 * apart from a session that had a merge in its hands and said
	 * nothing.
	 */
	readonly byLoop?: true;
	/**
	 * Where a person opens it, when it has a web page: the launcher
	 * opens a change by it, since `ref` drops the change's owner.
	 */
	readonly url?: string;
	/**
	 * The commit a merged change landed as, when its host says, as hex:
	 * the launcher tells by it whether the change has reached the
	 * machine, once a switch builds a revision that holds it.
	 */
	readonly commit?: string;
	/**
	 * The branch a merged change landed on, when its host says: a change
	 * merged into a stacked parent's branch reaches no machine until that
	 * parent lands on trunk, so only one landed on trunk is matched.
	 */
	readonly onto?: string;
	/**
	 * The areas of its repository a merged change touched, those most of
	 * its files are in first (changed-areas.ts): what the mesh says a
	 * quest works on, by the ones it led (lib/mesh/led-areas.ts).
	 * Missing where nothing touched one, and from a plan item.
	 */
	readonly areas?: readonly string[];
	/**
	 * What makes it an approval, and no merge: a review the session
	 * approved another's change with. It says no `url`, which a merge
	 * says, so nothing that waits on a change's merge reads it as one.
	 */
	readonly approval?: Approval;
	/**
	 * What makes it the session's posts on a change, and no merge: the
	 * reviews and remarks it posted there in the person's name. It says
	 * no `url` and no `person` either, so nothing reads it as a merge
	 * or as something for them to try.
	 */
	readonly posted?: Post;
}

/**
 * What a session posted on one change in the person's name: the
 * newest post, and how many it stands for. Each post is said again
 * under the one name its change has in the session, so a session
 * that reviews, replies and reacts holds one of a presence's few
 * landings a change, never one a post.
 */
export interface Post {
	/** The newest post: a review, or a remark outside one. */
	readonly kind: "review" | "remark";
	/** The change: its page, or its label where its host gives none. */
	readonly change: string;
	/** Who wrote the change, as its host names them, where it was read. */
	readonly author?: string;
	/** A review's verdict, where its draft gave one. */
	readonly verdict?: "comment" | "request-changes" | "approve";
	/**
	 * What let it go: the change being their own, a line of theirs,
	 * their ask of the start, their list, or what they arranged with
	 * its author at their node.
	 */
	readonly on: (typeof POSTED_ON)[number];
	/** How many posts the session has made on the change, this one counted. */
	readonly posts: number;
}

/** Each word a post's landing says for what let it go. */
const POSTED_ON = [
	"own",
	"line",
	"start",
	"list",
	"bidding",
	"arrangement",
] as const;

/** Whether a landing's `posted` is one, as this version says it. */
function isPost(data: unknown): data is Post {
	if (!isRecord(data)) return false;
	const { kind, change, author, verdict, on, posts } = data;
	return (
		(kind === "review" || kind === "remark") &&
		typeof change === "string" &&
		change !== "" &&
		(author === undefined || typeof author === "string") &&
		(verdict === undefined ||
			verdict === "comment" ||
			verdict === "request-changes" ||
			verdict === "approve") &&
		POSTED_ON.some((one) => one === on) &&
		typeof posts === "number" &&
		Number.isInteger(posts) &&
		posts >= 1
	);
}

/**
 * An approving review a session posted on a change the person's list
 * of authors doesn't cover. Such a review goes with no word of theirs
 * typed for it, so it is said as a landing, where they read what
 * their sessions landed, and can be taken back from there
 * (approvals.ts).
 */
export interface Approval {
	/** The change approved: its page, or its label where its host gives none. */
	readonly change: string;
	/** Who wrote the change, as its host names them, where it was read. */
	readonly author?: string;
	/** The review, by the id its host gave it, where it gave one. */
	readonly review?: string;
	/**
	 * The person's newest line in the session as the review went, cut
	 * short; none where only its node vouches for its start.
	 */
	readonly on?: string;
	/** Once taken back: when, and `dismissed` or why it wasn't, in words. */
	readonly withdrawn?: { readonly at: string; readonly how: string };
}

/** Whether a landing's `approval` is one, as this version says it. */
function isApproval(data: unknown): data is Approval {
	if (!isRecord(data)) return false;
	const { change, author, review, on, withdrawn } = data;
	const said = (value: unknown) =>
		value === undefined || typeof value === "string";
	return (
		typeof change === "string" &&
		change !== "" &&
		said(author) &&
		said(review) &&
		said(on) &&
		(withdrawn === undefined ||
			(isRecord(withdrawn) &&
				typeof withdrawn.at === "string" &&
				typeof withdrawn.how === "string"))
	);
}

/**
 * A commit id as git writes one, whole or shortened: what a revision
 * lookup is handed, so nothing else is.
 */
const COMMIT = /^[0-9a-f]{7,64}$/;

/** Whether a payload is a landing, as this version says one. */
export function isLanding(data: unknown): data is Landing {
	if (typeof data !== "object" || data === null) return false;
	const {
		at,
		ref,
		what,
		person,
		nothingForPerson,
		noticeKind,
		undo,
		wrong,
		untold,
		byFault,
		byLoop,
		url,
		commit,
		onto,
		areas,
		approval,
		posted,
	} = data as Record<string, unknown>;
	return (
		typeof at === "string" &&
		typeof ref === "string" &&
		ref !== "" &&
		typeof what === "string" &&
		(person === undefined || typeof person === "string") &&
		(nothingForPerson === undefined || nothingForPerson === true) &&
		// Whatever word it holds: a record a later harness wrote with a
		// kind this one doesn't know would otherwise fall out of every
		// count of what landed.
		(noticeKind === undefined || typeof noticeKind === "string") &&
		(undo === undefined || typeof undo === "string") &&
		(wrong === undefined || typeof wrong === "string") &&
		(untold === undefined || untold === true) &&
		(byFault === undefined || byFault === true) &&
		(byLoop === undefined || byLoop === true) &&
		(url === undefined || typeof url === "string") &&
		(commit === undefined ||
			(typeof commit === "string" && COMMIT.test(commit))) &&
		(onto === undefined || typeof onto === "string") &&
		(areas === undefined ||
			(Array.isArray(areas) &&
				areas.every((area) => typeof area === "string"))) &&
		(approval === undefined || isApproval(approval)) &&
		(posted === undefined || isPost(posted))
	);
}

/** What is said of a landing, before it is made one line each and timed. */
export interface LandingSaid {
	ref: string;
	what: string;
	person?: string;
	noticeKind?: SaidNoticeKind;
	undo?: string | undefined;
	wrong?: string | undefined;
	untold?: true;
	byFault?: true;
	byLoop?: true;
	url?: string;
	commit?: string;
	onto?: string;
	areas?: readonly string[];
	approval?: Approval;
	posted?: Post;
}

/**
 * The landing `landed` says, at `now`, said on no bus: what the
 * machine keeps of a landing no session is left to say
 * (lib/mesh/looks/left-quests.ts). A line that is the one word saying
 * its change alters nothing the person meets (landing-line.ts) is
 * kept as no line, by whichever road it came: a merge, a queue's
 * note or a keeper's loop, and the landing is marked as one whose
 * merge said so.
 */
export function landingFrom(
	landed: LandingSaid,
	now: number = Date.now(),
): Landing {
	const nothing = saysNothing(landed.person);
	const person = landed.person && !nothing ? oneLine(landed.person) : "";
	const undo = landed.undo ? oneLine(landed.undo) : "";
	const wrong = wrongSaid(landed.wrong);
	const url = landed.url?.trim() ?? "";
	const said = landed.commit?.trim().toLowerCase() ?? "";
	// Anything but a commit id is left out rather than sent on to a
	// revision lookup.
	const commit = COMMIT.test(said) ? said : "";
	const onto = landed.onto?.trim() ?? "";
	return {
		at: new Date(now).toISOString(),
		ref: landed.ref,
		what: oneLine(landed.what),
		...(person ? { person } : {}),
		...(nothing ? { nothingForPerson: true } : {}),
		...(landed.noticeKind ? { noticeKind: landed.noticeKind } : {}),
		...(undo ? { undo } : {}),
		...(wrong ? { wrong } : {}),
		...(landed.untold ? { untold: true } : {}),
		...(landed.untold && landed.byFault ? { byFault: true } : {}),
		...(landed.untold && landed.byLoop ? { byLoop: true } : {}),
		...(url ? { url } : {}),
		...(commit ? { commit } : {}),
		...(onto ? { onto } : {}),
		...(landed.areas && landed.areas.length > 0
			? { areas: [...landed.areas] }
			: {}),
		...(landed.approval ? { approval: landed.approval } : {}),
		...(landed.posted ? { posted: landed.posted } : {}),
	};
}

/**
 * Say on `bus` that `ref` landed now, answering the landing as said.
 * An approval taken back is said again at the time it was first said,
 * so it reads as the same landing.
 *
 * A session started as a rehearsal says none: a landing is listed for
 * its person whatever line it bears, and nothing a rehearsal lays
 * reaches a list of theirs (rehearsal.ts). What landed is still in
 * the plan or the pull request it came from.
 */
export function sayLanded(
	bus: Pick<EventBus, "emit">,
	landed: LandingSaid,
	now: number = Date.now(),
): Landing {
	const landing = landingFrom(landed, now);
	if (rehearsalHere()) return landing;
	try {
		bus.emit(SESSION_LANDED, landing);
	} catch {
		// A bus nobody can say on, after a reload: the landing is still in
		// the plan or the pull request it came from.
	}
	return landing;
}

/** Said on the bus, with its URL, when a session closes a change unmerged. */
export const SESSION_CLOSED_CHANGE = "session:change-closed:v1";

/**
 * Say on `bus` that the change at `url` was closed without merging, so
 * whatever waited on it, such as a look the person was pointed at, can
 * stop waiting.
 */
export function sayClosed(bus: Pick<EventBus, "emit">, url: string): void {
	try {
		bus.emit(SESSION_CLOSED_CHANGE, { url });
	} catch {
		// A bus nobody can say on, after a reload: a look at it waits for
		// the person to clear it.
	}
}

/** Hear every change a session closes, by its URL. Returns a disposer. */
export function onClosed(
	bus: EventBus,
	listener: (url: string) => void,
): () => void {
	return bus.on(SESSION_CLOSED_CHANGE, (data) => {
		if (typeof data !== "object" || data === null) return;
		const { url } = data as Record<string, unknown>;
		if (typeof url === "string" && url !== "") listener(url);
	});
}

/** Said on the bus, with their URLs, when a session proposes changes. */
export const SESSION_PROPOSED_CHANGES = "session:changes-proposed:v1";

/**
 * Say on `bus` that this session proposed the changes at `urls`, so the
 * mesh keeps them off the person's look list past a rollover
 * (lib/mesh/looks/own-changes.ts). A change its backend gave no URL is
 * left out; nothing is said when none is named.
 */
export function sayProposed(
	bus: Pick<EventBus, "emit"> | undefined,
	urls: readonly (string | undefined)[],
): void {
	const named = urls
		.map((url) => url?.trim() ?? "")
		.filter((url) => url !== "");
	if (bus === undefined || named.length === 0) return;
	try {
		bus.emit(SESSION_PROPOSED_CHANGES, { urls: named });
	} catch {
		// A bus nobody can say on, after a reload: the session's log still
		// holds the answer that named them, which show_person also reads.
	}
}

/** Hear every change a session proposes, by their URLs. Returns a disposer. */
export function onProposed(
	bus: EventBus,
	listener: (urls: string[]) => void,
): () => void {
	return bus.on(SESSION_PROPOSED_CHANGES, (data) => {
		if (!isRecord(data) || !Array.isArray(data.urls)) return;
		const named = data.urls.filter(
			(url): url is string => typeof url === "string" && url !== "",
		);
		if (named.length > 0) listener(named);
	});
}

/** Say on `bus` that what landed as `ref` is taken back: a plan item unticked. */
export function sayUnlanded(bus: Pick<EventBus, "emit">, ref: string): void {
	try {
		bus.emit(SESSION_UNLANDED, { ref });
	} catch {
		// A bus nobody can say on, after a reload: the landing lapses in a day.
	}
}

/** Hear every landing taken back, by its ref. Returns a disposer. */
export function onUnlanded(
	bus: EventBus,
	listener: (ref: string) => void,
): () => void {
	return bus.on(SESSION_UNLANDED, (data) => {
		if (typeof data !== "object" || data === null) return;
		const { ref } = data as Record<string, unknown>;
		if (typeof ref === "string" && ref !== "") listener(ref);
	});
}

/** Hear every landing. Returns a disposer. */
export function onLanded(
	bus: EventBus,
	listener: (landing: Landing) => void,
): () => void {
	return bus.on(SESSION_LANDED, (data) => {
		if (isLanding(data)) listener(unmarkedWhereUnknown(data));
	});
}

/** `landing` as heard: without a kind of notice this version doesn't know. */
function unmarkedWhereUnknown(landing: Landing): Landing {
	if (landing.noticeKind === undefined || isSaidNoticeKind(landing.noticeKind))
		return landing;
	const { noticeKind: _unknown, ...unmarked } = landing;
	return unmarked;
}

/**
 * When `landing` last moved: when its approval was answered, where it
 * was, else when it landed. An approval taken back is said again at
 * the time it was first said, which may be days before its answer, and
 * a session on another machine tells the person's list of that answer
 * through its presence alone.
 */
function movedAt(landing: Landing): number {
	const answered = Date.parse(landing.approval?.withdrawn?.at ?? "");
	return Number.isNaN(answered) ? Date.parse(landing.at) : answered;
}

/**
 * The landings still standing at `now`: those that moved within the
 * day, the newest to move first, at most five.
 */
export function standing(landings: readonly Landing[], now: number): Landing[] {
	return landings
		.filter((one) => now - movedAt(one) < LANDINGS_FOR_MS)
		.sort((a, b) => movedAt(b) - movedAt(a))
		.slice(0, MOST_LANDINGS);
}

/** `landings` with `landing` added, in place of any earlier one of its ref. */
export function withLanding(
	landings: readonly Landing[],
	landing: Landing,
	now: number,
): Landing[] {
	return standing(
		[landing, ...landings.filter((one) => one.ref !== landing.ref)],
		now,
	);
}

/** `landings` without the one of `ref`. */
export function withoutLanding(
	landings: readonly Landing[],
	ref: string,
): Landing[] {
	return landings.filter((one) => one.ref !== ref);
}

/**
 * Whether `text` names one of `landings`: a change by its number, as
 * `#920` or `PR 920`, or a plan item by its document's id.
 */
export function namesLanding(
	text: string,
	landings: readonly Landing[],
): boolean {
	return landings.some((landing) => {
		const hash = landing.ref.lastIndexOf("#");
		if (hash < 0) return text.includes(landing.ref);
		const before = landing.ref.slice(0, hash);
		const number = landing.ref.slice(hash + 1);
		if (/^[A-Z]+-\d{8}-[A-Z0-9]+$/.test(before)) return text.includes(before);
		if (!/^\d+$/.test(number)) return text.includes(landing.ref);
		return new RegExp(`(?:#|\\bPR )${number}\\b`).test(text);
	});
}
