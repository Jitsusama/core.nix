/**
 * A node that keeps what the person bid of a change and arranged with
 * its author, stood in for a session's own, and a session nobody is
 * behind over one of morgan's changes: what the cases on a post the
 * person bid on drive.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname } from "node:path";
import { vi } from "vitest";
import { postedFile } from "../../../lib/core/review/posting/posted.ts";
import {
	SHOWN_ENTRY,
	WENT_ENTRY,
} from "../../../lib/core/review/posting/shown.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import {
	answerShown,
	type HeldReview,
	type Shown,
} from "../../../lib/internal/session/held-review.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { dir, node } from "../../support/worker-node.ts";
import { drivenOver, link, windowHolding } from "./asked-review.ts";

/** The instant a say of his was made, `ago` milliseconds before now. */
export const made = (ago: number) => new Date(Date.now() - ago).toISOString();

/** A minute, in milliseconds. */
export const MINUTE = 60_000;

/** His bidding on morgan's change `pull`, as a node lists it. */
export const bid = (pull: number, mode: string, at = made(MINUTE)) => ({
	key: `bidding:["${link(pull)}","person"]`,
	kind: "bidding",
	change: link(pull),
	person: "person",
	mode,
	by: "press",
	surface: "launcher",
	at,
});

/** His arrangement with morgan for the repository, as a node lists it. */
export const arranged = (over: object = {}) => ({
	kind: "arrangement",
	person: "person",
	host: "github.com",
	author: "Morgan",
	repository: "harbour/wharf",
	paths: [],
	mode: "post",
	state: "stands",
	by: "press",
	surface: "launcher",
	at: made(MINUTE),
	...over,
});

/**
 * Stand a node in as at home, where no worker socket is named and the
 * machine's node serves in the account's own runtime folder: it holds
 * `held` as {@link nodeHolding}'s does, and is reached at the node's
 * own socket there, which any command of the account could listen at
 * in its place.
 */
export const nodeAtHome = async (held: Record<string, object[]>) => {
	const heard = await nodeHolding(held);
	mkdirSync(`${dir}/home/mycelium`, { recursive: true });
	symlinkSync(`${dir}/worker.sock`, `${dir}/home/mycelium/tern.sock`);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, "");
	vi.stubEnv("AGENTS_RUNTIME_DIR", "");
	vi.stubEnv("XDG_RUNTIME_DIR", `${dir}/home`);
	vi.stubEnv("MYCELIUM_REALM", "tern");
	return heard;
};

/** What a node says of the session's start, `asked` laid beside its hold. */
const started = (asked: object = {}) =>
	JSON.stringify({
		Ok: {
			StartedOwn: {
				held: "hold-9",
				by: "unknown",
				at: Date.now() - MINUTE,
				...asked,
			},
		},
	});

/** What a node says of a start nobody it can name asked. */
const NOBODYS_START = started();

/** What a node says of a start the person asked at their desk, `ago` before now. */
export const personsStart = (ago: number) =>
	started({
		asked: {
			by: "person",
			at: Date.now() - ago,
			words: "c".repeat(64),
			from: "kestrel",
		},
	});

/** What a node says of a start a cell asked, saying the person was behind it. */
export const cellsStart = (ago: number) =>
	started({
		asked_of: {
			address: "CELL42",
			at: Date.now() - ago,
			words: "c".repeat(64),
			joined: 0,
		},
	});

/**
 * Stand a node in for the session's own, which lists `held` by kind
 * over the daemon interface as it holds them when asked, knows no
 * kind it holds none of, and says `start` of the session's start:
 * that nobody asked it, where a case says no other.
 */
export const nodeHolding = async (
	held: Record<string, object[]>,
	start = NOBODYS_START,
) => {
	const heard = await node((asked) => {
		if (!isRecord(asked) || asked.ask === undefined) return [start];
		if (asked.ask === "hello") return ['{"id":1,"domain":"node"}'];
		const records = held[String(asked.kind)];
		return records === undefined
			? ['{"id":2,"error":{"code":"unknown-kind","message":"none such"}}']
			: [JSON.stringify({ id: 2, records })];
	});
	vi.stubEnv(WORKER_SOCKET_VARIABLE, `${dir}/worker.sock`);
	return heard;
};

/** The entry a press told to a session that their node kept none of is kept as. */
const UNKEPT = "review-press-unkept";

/** What the review tools append that their own later reads go by. */
const KEPT_IN_THE_LOG = [SHOWN_ENTRY, WENT_ENTRY, UNKEPT];

/**
 * A session over morgan's change `pull`, driven from the window `ctx`,
 * its host answering `more` beside the change, with the mesh stood in
 * for: each held review it is asked to show is
 * kept in `rows` and answered as `mesh.answers` says, laid at first.
 */
export const over = (
	pull: number,
	ctx: ReturnType<typeof windowHolding> = windowHolding(),
	more: object = {},
) => {
	const session = drivenOver(pull, ctx, more);
	const rows: HeldReview[] = [];
	// Laid, until a case has the mesh answer otherwise.
	const mesh: { answers: Shown } = { answers: { laid: true } };
	answerShown(session.stub.pi.events, async (review) => {
		rows.push(review);
		return mesh.answers;
	});
	// pi writes what an extension appends into the session's log; the
	// stand-in keeps it apart, so each showing, what each publish a
	// press let go left, and each press told that their node kept none
	// of, is carried over as pi would write it.
	let carried = 0;
	const logs = () => {
		for (const one of session.stub.entries.slice(carried)) {
			if (!KEPT_IN_THE_LOG.includes(one.customType)) continue;
			ctx.sessionManager.appendCustomEntry(one.customType, one.data);
		}
		carried = session.stub.entries.length;
	};
	return {
		...session,
		rows,
		mesh,
		logs,
		/**
		 * The session is told the person picked `label` on the row that
		 * opens `file`, in the words the mesh tells a pick in.
		 */
		told: (label: string, file: string) =>
			ctx.sessionManager.appendCustomMessageEntry(
				"mesh-look-picked",
				`The person picked "${label}" on the look "Review of Harbour/world#${pull}" (${file}).`,
				true,
			),
		/** Each press told to the session that their node kept none of. */
		unkept: () =>
			session.stub.entries
				.filter((one) => one.customType === UNKEPT)
				.map((one) => one.data),
		/** The person types `line` to the session, as its log keeps it. */
		types: (line: string) =>
			ctx.sessionManager.appendMessage({
				role: "user",
				content: line,
				timestamp: Date.now(),
			}),
		/** Queue thread 1's resolution in the draft, sending nothing. */
		resolves: () =>
			session.call("review_draft", pull, { action: "resolve", thread: 1 }, ctx),
		reviews: (verdict = "comment") => session.reviewsAs(verdict),
		/** Draft `verdict` over what the draft holds, sending nothing. */
		drafts: (verdict: string, body = "Looks fine in the shallow end.") =>
			session.call(
				"review_draft",
				pull,
				{ action: "verdict", verdict, body },
				ctx,
			),
		publishes: () =>
			session.call("review_draft", pull, { action: "publish" }, ctx),
		plans: () => session.call("review_draft", pull, { action: "plan" }, ctx),
	};
};

/** What each post the record holds went on. */
export const wentOn = () =>
	existsSync(postedFile())
		? readFileSync(postedFile(), "utf8")
				.trimEnd()
				.split("\n")
				.map((line) => JSON.parse(line).on)
		: [];

/** Keep `authors` as the person's list in the package config. */
export const listing = (authors: unknown) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting: { authors } } } }),
	);
};
