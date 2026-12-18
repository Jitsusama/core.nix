/**
 * What the program a home machine's act runs does with a review sent
 * it by a machine the pull's host refuses
 * (`scripts/pi-review-at-home.ts` runs it; `asked.ts` says the whole
 * road).
 *
 * Its words are the row's own, written by the machine's
 * configuration, then the one page the node hands on from the session
 * that asked, and the draft is its standard input:
 *
 *     --host NAME [--host NAME]... PAGE < draft
 *
 * The node holds the page to the row's list before anything runs. The
 * program holds it to the `--host` words again, since anything of the
 * account can start it without the node, and to the one shape a
 * pull's page has. It then reads the pull from the host with this
 * machine's sign-in, judges the post by that and by what this machine
 * keeps (`judge.ts`), holds every body to the gates a post in the
 * person's name passes on any machine, and posts the review as one
 * request, a remark whose line is not in the diff going into its
 * summary. What it posted is one line in a record here, which is what
 * tells the next ask that a pull has its review, or its approval.
 *
 * The person's say is asked twice. Reading the host takes a second or
 * two, and a decline or a bid to be shown the review made meanwhile
 * would be missed, so it is asked again as the last step before the
 * record's line and the post, and judged again by that answer
 * (`node-said.ts` says what each road hears then).
 */

import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import { dirname } from "node:path";
import { isRecord } from "../../../../internal/record.ts";
import { detectProseViolations } from "../../../../prose/index.ts";
import { type Exec, run } from "../../../exec/index.ts";
import type { ChangeRef } from "../../change.ts";
import { type DiffModel, parseUnifiedDiff } from "../../diff.ts";
import { compilePlan } from "../../draft/plan.ts";
import { publishPlan } from "../../draft/publish.ts";
import { addFinding, emptyDraft, setVerdict } from "../../draft/state.ts";
import type { ReviewProvider } from "../../provider.ts";
import { queuesMerge } from "../merge-command.ts";
import {
	type HomeKeeps,
	judged,
	type KeptPost,
	type PullSaid,
} from "./judge.ts";
import type { SaidOf, SayAsked } from "./node-said.ts";
import { NO_NAME, rowOf, unlistedBy } from "./push-at-home.ts";
import {
	draftFrom,
	ENDS,
	type HomeDraft,
	type HomePosted,
	isVerdict,
	type LetBy,
	linesAlone,
	postedWritten,
} from "./wire.ts";

/** The pull the program is asked of, or why it reads none. */
export type Asked =
	| {
			readonly ok: true;
			/** The pull's page, as it was asked. */
			readonly page: string;
			readonly host: string;
			readonly owner: string;
			readonly repo: string;
			readonly number: string;
	  }
	| { readonly ok: false; readonly why: string };

/** How the words are written, said where they are in no shape. */
const SHAPE =
	"its words are --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE, the page a pull's, as https://HOST/OWNER/NAME/pull/NUMBER";

/** A pull's page, and nothing after its number. */
const PULL_PAGE =
	/^https:\/\/([a-z0-9.-]+)\/([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+)\/pull\/([1-9]\d*)$/;

/**
 * The words read: the row's, then the page last. `does` says what
 * this machine does on a listed host for another machine. A row that
 * names repositories, each as OWNER/NAME or OWNER/* for every one of
 * an owner's, holds the act to them; one that names none lets it go
 * to any repository on a listed host.
 */
export function asked(
	words: readonly string[],
	does = "a review is posted on",
): Asked {
	const row = rowOf(words.slice(0, -1));
	const page = words.at(-1) ?? "";
	const [, host, owner, repo, number] = PULL_PAGE.exec(page) ?? [];
	if (
		row === undefined ||
		host === undefined ||
		owner === undefined ||
		repo === undefined ||
		number === undefined ||
		NO_NAME.test(owner) ||
		NO_NAME.test(repo)
	) {
		return { ok: false, why: SHAPE };
	}
	const why = unlistedBy(row, host, owner, repo, `${does} for another machine`);
	return why === undefined
		? { ok: true, page, host, owner, repo, number }
		: { ok: false, why };
}

/** A text `value` holds under `key`, or nothing. */
function text(value: unknown, key: string): string | undefined {
	const held = isRecord(value) ? value[key] : undefined;
	return typeof held === "string" && held !== "" ? held : undefined;
}

/** What `gh api` answered `route`, as JSON. */
async function api(
	exec: Exec,
	route: string[],
	what: string,
): Promise<unknown> {
	const out = await run(exec, "gh", ["api", ...route], what);
	return out.trim() === "" ? {} : JSON.parse(out);
}

/**
 * What the host says of the pull `ask` names, read through `gh` with
 * this machine's sign-in: whether it is open, its head, its author,
 * who is signed in and whether they are asked to review it. The
 * paths it touches are read from `diff` only where a rule asks: none
 * where its diff can't be read or a file of it shows no path, since a
 * file left out may lie outside the folders a rule holds it to.
 *
 * @throws Where the host does not say the pull's state, head or author.
 */
export async function pullSaid(
	exec: Exec,
	ask: Asked & { ok: true },
	key: string,
	diff: () => Promise<DiffModel | undefined>,
): Promise<PullSaid & { readonly account?: string }> {
	const route = `repos/${ask.owner}/${ask.repo}/pulls/${ask.number}`;
	const [pull, viewer] = await Promise.all([
		api(exec, [route], `reading pull request ${ask.number}`),
		api(exec, ["user"], "asking who is signed in"),
	]);
	const state = text(pull, "state");
	const head = text(isRecord(pull) ? pull.head : undefined, "sha");
	const user = isRecord(pull) ? pull.user : undefined;
	const author = text(user, "login");
	if (state === undefined || head === undefined || author === undefined) {
		throw new Error(
			`the host did not say the state, head and author of pull request ${ask.number}`,
		);
	}
	const signedIn = text(viewer, "login");
	const requested =
		isRecord(pull) && Array.isArray(pull.requested_reviewers)
			? pull.requested_reviewers
			: [];
	const account = isRecord(user) ? user.id : undefined;
	return {
		open: state === "open",
		head,
		author,
		signedIn,
		asked:
			signedIn !== undefined &&
			requested.some(
				(one) => text(one, "login")?.toLowerCase() === signedIn.toLowerCase(),
			),
		repo: key,
		paths: async () => {
			const paths = new Set<string>();
			for (const file of (await diff())?.files ?? []) {
				if (!file.oldPath && !file.newPath) return [];
				if (file.oldPath) paths.add(file.oldPath);
				if (file.newPath) paths.add(file.newPath);
			}
			return [...paths];
		},
		...(typeof account === "number" ? { account: String(account) } : {}),
	};
}

/** The reviews this road posted, as the record at `file` keeps them. */
export function keptIn(file: string): KeptPost[] {
	let lines: string[];
	try {
		lines = readFileSync(file, "utf8").split("\n");
	} catch {
		// No record yet: this road has posted nothing from this machine.
		return [];
	}
	const kept: KeptPost[] = [];
	for (const line of lines) {
		let one: unknown;
		try {
			one = JSON.parse(line);
		} catch {
			// A blank line, or one cut short by a crash, says nothing.
			continue;
		}
		const pull = text(one, "pull");
		const head = text(one, "head");
		const verdict = text(one, "verdict");
		if (pull === undefined || head === undefined) continue;
		if (isRecord(one) && one.undone === true) {
			// A post the host did not take: the line written before it goes.
			const at = kept
				.map((post) => post.pull === pull && post.head === head)
				.lastIndexOf(true);
			if (at >= 0) kept.splice(at, 1);
		} else if (isVerdict(verdict)) {
			kept.push({ pull, head, verdict });
		}
	}
	return kept;
}

/**
 * Why a body of `draft` may not be posted in the person's name, or
 * nothing where each may: none opens with the command that queues a
 * merge, none bears a mark of our workings, as `workings` reads them,
 * and each keeps the prose standard.
 */
export function gated(
	draft: HomeDraft,
	workings: (bodies: readonly string[]) => string | undefined,
): string | undefined {
	const bodies = [draft.body, ...draft.remarks.map((one) => one.body)].filter(
		(body) => body.trim() !== "",
	);
	if (bodies.some(queuesMerge)) {
		return "a body opens with the command that queues a merge, and a review says no merge";
	}
	const marks = workings(bodies);
	if (marks !== undefined) return marks;
	const rules = new Set(
		bodies
			.flatMap((body) => detectProseViolations(body))
			.map((one) => one.rule),
	);
	return rules.size === 0
		? undefined
		: `the prose standard holds for what goes on another's change: ${[...rules].join("; ")}`;
}

/** What the program needs of the machine it runs on. */
export interface HomeDeps {
	readonly exec: Exec;
	/** The provider the pull's host is reached by, with this machine's sign-in. */
	readonly provider: ReviewProvider;
	/** The change the page names, as that provider spells it, or nothing. */
	readonly change: (page: string) => ChangeRef | null;
	/** The list and the accounts this machine's config keeps. */
	readonly config: () => Promise<Pick<HomeKeeps, "listed" | "own">>;
	/**
	 * What the person said of a post on the pull at this machine's
	 * node, as it stands at each ask: asked once to judge and again as
	 * the post would leave.
	 */
	readonly node: (of: SaidOf) => Promise<SayAsked>;
	/** The marks of our workings in bodies, or nothing where they bear none. */
	readonly workings: (bodies: readonly string[]) => string | undefined;
	/** The record of what this road posted. */
	readonly record: string;
	readonly now?: () => number;
}

/** How the program ends: with what it posted, or why it posted nothing. */
export type Ended =
	| { readonly code: 0; readonly out: string }
	| { readonly code: number; readonly why: string };

/** The plan's review as it lands: its page, and the remarks its summary took. */
async function post(
	deps: HomeDeps,
	change: ChangeRef,
	draft: HomeDraft,
	diff: DiffModel | undefined,
): Promise<{ url?: string; inBody: number }> {
	let state = emptyDraft("home", { kind: "change", change });
	for (const remark of draft.remarks) {
		state = addFinding(state, {
			anchor: {
				subject: "line",
				path: remark.path,
				blob: remark.side,
				line: remark.line,
				...(remark.startLine === undefined
					? {}
					: { startLine: remark.startLine }),
			},
			body: remark.body,
		});
	}
	state = setVerdict(state, draft.verdict, draft.body);
	const capabilities = linesAlone(deps.provider.capabilities(change.repo));
	// A diff that can't be read leaves each line to the host to judge.
	const plan = compilePlan(state, { capabilities, ...(diff ? { diff } : {}) });
	const review = plan.ops.find((op) => op.kind === "review");
	const [refused] = plan.refused;
	if (review === undefined || refused !== undefined) {
		// Never a review of another verdict than the one that was sent.
		throw new Error(
			refused === undefined
				? "the draft compiled to no review this host takes"
				: `the host takes no ${refused.subject} here: ${refused.reason}`,
		);
	}
	const outcome = await publishPlan({ ...plan, ops: [review] }, deps.provider);
	const [landed] = outcome.outcomes;
	if (landed === undefined || !landed.ok) {
		throw new Error(landed?.error ?? "the host took no review");
	}
	return {
		...(landed.posted?.url === undefined ? {} : { url: landed.posted.url }),
		inBody: plan.degraded.length,
	};
}

/**
 * Write one line of this road's record of `draft` on `page`: that it
 * is being posted, or, with `undone`, that the host did not take it.
 *
 * @throws Where the record can't be written.
 */
function keep(
	deps: HomeDeps,
	page: string,
	draft: HomeDraft,
	said: { bytes: number; on: LetBy } | { undone: true },
): void {
	mkdirSync(dirname(deps.record), { recursive: true });
	appendFileSync(
		deps.record,
		`${JSON.stringify({
			at: new Date((deps.now ?? Date.now)()).toISOString(),
			pull: page,
			head: draft.head,
			verdict: draft.verdict,
			...said,
		})}\n`,
		{ mode: 0o600 },
	);
}

/**
 * Post `draft` with its line of the record written first, so a
 * record that can't be written posts nothing: one review a head and
 * an approval that stays are read from it. A post the host did not
 * take has its line taken back; where that can't be written either,
 * the line stands and this road posts no second review at that head.
 */
async function recorded(
	deps: HomeDeps,
	page: string,
	draft: HomeDraft,
	said: { bytes: number; on: LetBy },
	posts: () => Promise<{ url?: string; inBody: number }>,
): Promise<{ url?: string; inBody: number }> {
	try {
		keep(deps, page, draft, said);
	} catch (error) {
		throw new Error(
			`this machine's record of what it posts could not be written, so nothing was posted: ${error instanceof Error ? error.message : String(error)}`,
		);
	}
	try {
		return await posts();
	} catch (error) {
		try {
			keep(deps, page, draft, { undone: true });
		} catch {
			// The line stands: closed, as the comment above says.
		}
		throw error;
	}
}

/**
 * What ends the program where a node listed the person's biddings at
 * the first ask and none does as the post would leave.
 */
const UNHEARD_SINCE =
	"this machine's node listed what the person bid as the pull was first read and lists nothing as the post would leave, so a decline of theirs since can't be told; ask the act again";

/**
 * What lets `draft` go on the pull `of` names, by the person's `said`
 * as one ask heard it and what this machine keeps, its record read
 * now; or how the program ends where nothing does, or their say did
 * not read or is too old.
 */
async function letBy(
	said: SayAsked,
	of: SaidOf,
	draft: HomeDraft,
	config: Pick<HomeKeeps, "listed" | "own">,
	record: string,
): Promise<LetBy | (Ended & { readonly why: string })> {
	if (said?.says === "unread") return { code: ENDS.shape, why: said.why };
	if (said?.says === "old") return { code: ENDS.old, why: said.why };
	const verdict = await judged(draft, of.page, of.pull, {
		...config,
		// Where no node lists their biddings, the list alone decides.
		...(said === undefined || said.says === "unheard" ? {} : { node: said }),
		kept: keptIn(record),
	});
	return verdict.posts ? verdict.on : { code: verdict.ends, why: verdict.why };
}

/**
 * Do what the program is asked by `words` and the draft `input`: post
 * the review where the rule lets it go, and say how it ended.
 */
export async function postAtHome(
	deps: HomeDeps,
	words: readonly string[],
	input: string,
): Promise<Ended> {
	const ask = asked(words);
	if (!ask.ok) return { code: ENDS.shape, why: ask.why };
	const draft = draftFrom(input);
	if ("unread" in draft) return { code: ENDS.shape, why: draft.unread };
	const change = deps.change(ask.page);
	if (change === null) {
		return {
			code: ENDS.shape,
			why: `${ask.page} is a page of no host this machine's program posts a review on`,
		};
	}
	// Read once, and only where a rule or the plan asks for it.
	let read: Promise<DiffModel | undefined> | undefined;
	const diff = () => {
		read ??= Promise.resolve(deps.provider.changes?.diff(change))
			.then((said) => (said === undefined ? undefined : parseUnifiedDiff(said)))
			.catch(() => undefined);
		return read;
	};
	try {
		const pull = await pullSaid(deps.exec, ask, change.repo.key, diff);
		const of: SaidOf = {
			page: ask.page,
			host: ask.host,
			repository: `${ask.owner}/${ask.repo}`,
			pull,
		};
		const config = await deps.config();
		const heard = await deps.node(of);
		const first = await letBy(heard, of, draft, config, deps.record);
		if ("code" in first) return first;
		const refused = gated(draft, deps.workings);
		if (refused !== undefined) return { code: ENDS.gate, why: refused };
		const read = await diff();
		// Asked again here, with only the record's line and the post to
		// follow: what the person said while the host was read holds it.
		const last = await deps.node(of);
		if (last?.says === "unheard" && heard?.says !== "unheard") {
			return { code: ENDS.old, why: UNHEARD_SINCE };
		}
		const on = await letBy(last, of, draft, config, deps.record);
		if ("code" in on) return on;
		const landed = await recorded(
			deps,
			ask.page,
			draft,
			{ bytes: Buffer.byteLength(input), on },
			() => post(deps, change, draft, read),
		);
		const posted: HomePosted = { ...landed, author: pull.author, on };
		return { code: 0, out: postedWritten(posted) };
	} catch (error) {
		return {
			code: ENDS.failed,
			why: error instanceof Error ? error.message : String(error),
		};
	}
}
