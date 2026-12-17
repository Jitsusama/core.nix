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
import type { SaidOf } from "./node-said.ts";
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
	"its words are --host NAME [--host NAME]... PAGE, the page a pull's, as https://HOST/OWNER/NAME/pull/NUMBER";

/** A pull's page, and nothing after its number. */
const PULL_PAGE =
	/^https:\/\/([a-z0-9.-]+)\/([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+)\/pull\/([1-9]\d*)$/;

/** The words read: the row's, then the page last. */
export function asked(words: readonly string[]): Asked {
	const hosts: string[] = [];
	const rows = words.slice(0, -1);
	for (let at = 0; at < rows.length; at += 2) {
		const value = rows[at + 1];
		if (rows[at] !== "--host" || !value) return { ok: false, why: SHAPE };
		hosts.push(value.toLowerCase());
	}
	const page = words.at(-1) ?? "";
	const [, host, owner, repo, number] = PULL_PAGE.exec(page) ?? [];
	if (
		hosts.length === 0 ||
		host === undefined ||
		owner === undefined ||
		repo === undefined ||
		number === undefined
	) {
		return { ok: false, why: SHAPE };
	}
	if (!hosts.includes(host)) {
		return {
			ok: false,
			why: `${host} is not on this machine's list of hosts a review is posted on for another machine`,
		};
	}
	return { ok: true, page, host, owner, repo, number };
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
		if (pull !== undefined && head !== undefined && isVerdict(verdict)) {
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
	/** What the person said of a post on the pull at this machine's node. */
	readonly node: (of: SaidOf) => Promise<HomeKeeps["node"]>;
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

/** Write down that this road posted `draft` on `page`. Never throws. */
function keep(
	deps: HomeDeps,
	page: string,
	draft: HomeDraft,
	bytes: number,
	on: LetBy,
): void {
	try {
		mkdirSync(dirname(deps.record), { recursive: true });
		appendFileSync(
			deps.record,
			`${JSON.stringify({
				at: new Date((deps.now ?? Date.now)()).toISOString(),
				pull: page,
				head: draft.head,
				verdict: draft.verdict,
				bytes,
				on,
			})}\n`,
			{ mode: 0o600 },
		);
	} catch {
		// The review has landed, and the pull's page shows it.
	}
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
		const [config, node] = await Promise.all([
			deps.config(),
			deps.node({
				page: ask.page,
				host: ask.host,
				repository: `${ask.owner}/${ask.repo}`,
				pull,
			}),
		]);
		const verdict = await judged(draft, ask.page, pull, {
			...config,
			...(node === undefined ? {} : { node }),
			kept: keptIn(deps.record),
		});
		if (!verdict.posts) return { code: verdict.ends, why: verdict.why };
		const refused = gated(draft, deps.workings);
		if (refused !== undefined) return { code: ENDS.gate, why: refused };
		const landed = await post(deps, change, draft, await diff());
		keep(deps, ask.page, draft, Buffer.byteLength(input), verdict.on);
		const posted: HomePosted = {
			...landed,
			author: pull.author,
			on: verdict.on,
		};
		return { code: 0, out: postedWritten(posted) };
	} catch (error) {
		return {
			code: ENDS.failed,
			why: error instanceof Error ? error.message : String(error),
		};
	}
}
