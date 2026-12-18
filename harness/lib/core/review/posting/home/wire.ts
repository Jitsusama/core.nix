/**
 * What crosses between a machine a host refuses and the person's own
 * machine, for a review posted there: the draft one way, and what
 * became of it the other.
 *
 * Both ends are here, so they hold one form. Toward the person's own
 * machine go the pull's page, as the act's one word, and the draft, as
 * one JSON object on the program's standard input: the commit the
 * review read, its verdict, its summary and its line remarks, and no
 * other key. All of it is written by a session that has read a
 * stranger's text, so each piece is taken as data of its kind and the
 * whole is refused for a key or a piece in any other shape: no flag,
 * path or command is read from it, and nothing in it says who asked
 * or why the review may be posted (`judge.ts` holds that rule).
 *
 * Back comes one small JSON object: the review's page, whose pull it
 * was and what let it go, as the person's own machine judged them.
 */

import { isRecord } from "../../../../internal/record.ts";
import type { Capabilities } from "../../capabilities.ts";
import type { Verdict } from "../../conversation.ts";

/** The act a machine declares for posting a review for another. */
export const HOME_ACT = "review-post";

/** The most bytes a draft is, as the act's row bounds its input. */
export const DRAFT_MOST_BYTES = 262_144;

/** How the program ends, by why no review was posted. */
export const ENDS = {
	/** Its words, the page or the draft are in no shape it reads. */
	shape: 3,
	/** The pull is closed, or its head is not the commit the review read. */
	moved: 4,
	/** Nothing the host or this machine says lets a review be posted there. */
	held: 5,
	/** A body is one the gates of a post in the person's name refuse. */
	gate: 6,
	/** This road posted a review of the pull at this head already. */
	again: 7,
	/** This road approved the pull, and no review was asked again since. */
	approved: 8,
	/** What was read of the person's say is too old to post by: ask again. */
	old: 9,
	/** The host could not be read, or took no review. */
	failed: 1,
} as const;

/** One remark on a line, or on a run of lines ending at it. */
export interface HomeRemark {
	readonly path: string;
	readonly line: number;
	/** The first line of a run, where the remark is on more than one. */
	readonly startLine?: number;
	/** Which side of the diff the line is on. */
	readonly side: "old" | "new";
	readonly body: string;
}

/** A review as it crosses to the person's own machine. */
export interface HomeDraft {
	/** The commit the review read, by its whole name. */
	readonly head: string;
	readonly verdict: Verdict;
	/** The summary; empty where the review has none. */
	readonly body: string;
	readonly remarks: readonly HomeRemark[];
}

/** What let a review go, as the person's own machine judged it. */
export type LetBy =
	/** The pull's author is on the list that machine's config keeps. */
	| { readonly by: "list" }
	/** The person's arrangement with the pull's author, kept by its node. */
	| {
			readonly by: "arrangement";
			readonly surface: string;
			readonly at: string;
	  };

/** A review the person's own machine posted. */
export interface HomePosted {
	/** The review's page, where the host gave one. */
	readonly url?: string;
	/** Who wrote the pull, as the host names them. */
	readonly author: string;
	readonly on: LetBy;
	/** How many remarks went into the summary, their lines not in the diff. */
	readonly inBody: number;
}

/**
 * `here`, what a host can do, as both ends plan a review that
 * crosses: one request of a verdict, a summary and remarks on lines,
 * so a remark on a whole file goes into the summary.
 */
export function linesAlone(here: Capabilities): Capabilities {
	if (here.conversation === undefined) return here;
	return {
		...here,
		conversation: { ...here.conversation, fileLevelComments: "never" },
	};
}

/** A commit's whole name. */
const COMMIT = /^[0-9a-f]{40}$/;

const VERDICTS: readonly string[] = ["approve", "request-changes", "comment"];

/** Whether `value` is a verdict a review bears. */
export function isVerdict(value: unknown): value is Verdict {
	return typeof value === "string" && VERDICTS.includes(value);
}

/** `draft` as it is written to the program's standard input. */
export function draftWritten(draft: HomeDraft): string {
	return JSON.stringify({
		head: draft.head,
		verdict: draft.verdict,
		body: draft.body,
		remarks: draft.remarks.map((one) => ({
			path: one.path,
			line: one.line,
			...(one.startLine === undefined ? {} : { startLine: one.startLine }),
			side: one.side,
			body: one.body,
		})),
	});
}

/** Whether `value` holds exactly the keys `needs`, and of `may` any. */
function keyed(
	value: Record<string, unknown>,
	needs: readonly string[],
	may: readonly string[] = [],
): boolean {
	const keys = Object.keys(value);
	return (
		needs.every((key) => keys.includes(key)) &&
		keys.every((key) => needs.includes(key) || may.includes(key))
	);
}

/** A line's number: a whole one above none. */
function isLine(value: unknown): value is number {
	return typeof value === "number" && Number.isInteger(value) && value > 0;
}

/** The remark `value` is, or nothing where it is none. */
function remarkFrom(value: unknown): HomeRemark | undefined {
	if (
		!isRecord(value) ||
		!keyed(value, ["path", "line", "side", "body"], ["startLine"])
	) {
		return undefined;
	}
	const { path, line, startLine, side, body } = value;
	if (typeof path !== "string" || path === "" || path.includes("\u0000")) {
		return undefined;
	}
	if (!isLine(line) || (side !== "old" && side !== "new")) return undefined;
	if (typeof body !== "string" || body.trim() === "") return undefined;
	if (startLine !== undefined && (!isLine(startLine) || startLine > line)) {
		return undefined;
	}
	return {
		path,
		line,
		...(startLine === undefined ? {} : { startLine }),
		side,
		body,
	};
}

/**
 * The draft `text` holds, or why it holds none, in a line. Read as
 * the program at the person's own machine reads its standard input:
 * whole or not at all.
 */
export function draftFrom(
	text: string,
): HomeDraft | { readonly unread: string } {
	if (Buffer.byteLength(text) > DRAFT_MOST_BYTES) {
		return { unread: `the draft is more than ${DRAFT_MOST_BYTES} bytes` };
	}
	let value: unknown;
	try {
		value = JSON.parse(text);
	} catch {
		// Cut short, or no JSON at all: no draft.
		return { unread: "the draft is not one JSON object" };
	}
	if (
		!isRecord(value) ||
		!keyed(value, ["head", "verdict", "body", "remarks"])
	) {
		return {
			unread: "the draft's keys are not head, verdict, body and remarks alone",
		};
	}
	const { head, verdict, body, remarks } = value;
	if (typeof head !== "string" || !COMMIT.test(head)) {
		return { unread: "the draft's head is not a commit's whole name" };
	}
	if (!isVerdict(verdict)) {
		return {
			unread: "the draft's verdict is not approve, request-changes or comment",
		};
	}
	if (typeof body !== "string" || !Array.isArray(remarks)) {
		return { unread: "the draft's body is no text, or its remarks no list" };
	}
	const read = remarks.map(remarkFrom);
	const kept = read.filter((one) => one !== undefined);
	if (kept.length < read.length) {
		return {
			unread:
				"a remark of the draft is not a path, a line, a side (old or new) and a body",
		};
	}
	if (body.trim() === "" && kept.length === 0) {
		return { unread: "the draft holds no summary and no remark" };
	}
	return { head, verdict, body, remarks: kept };
}

/** `posted` as the program writes it on its standard output. */
export function postedWritten(posted: HomePosted): string {
	return JSON.stringify(posted);
}

/** What let a review go, as an answer says it, or nothing where it says none. */
function letBy(value: unknown): LetBy | undefined {
	if (!isRecord(value)) return undefined;
	if (value.by === "list") return { by: "list" };
	if (
		value.by === "arrangement" &&
		typeof value.surface === "string" &&
		typeof value.at === "string"
	) {
		return { by: "arrangement", surface: value.surface, at: value.at };
	}
	return undefined;
}

/**
 * The posted review an answer holds, or nothing where it holds none:
 * cut short, another program's words, or a piece in no shape.
 */
export function postedFrom(stdout: string): HomePosted | undefined {
	let value: unknown;
	try {
		value = JSON.parse(stdout);
	} catch {
		// Cut short, or no JSON at all: no answer.
		return undefined;
	}
	if (!isRecord(value)) return undefined;
	const on = letBy(value.on);
	if (
		on === undefined ||
		typeof value.author !== "string" ||
		typeof value.inBody !== "number" ||
		(value.url !== undefined && typeof value.url !== "string")
	) {
		return undefined;
	}
	return {
		...(value.url === undefined ? {} : { url: value.url }),
		author: value.author,
		on,
		inBody: value.inBody,
	};
}
