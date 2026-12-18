/**
 * A push to the branch of the person's own open pull, made on the
 * person's own machine for a machine the host refuses: what the
 * program the act `branch-push` runs does
 * (`scripts/pi-branch-push-at-home.ts`; `push.ts` says the road).
 *
 * The asker sends the branch's page as its word and, on standard
 * input, one line and a thin bundle. Nothing it says of itself lets a
 * push go. The host is asked, with this machine's sign-in, and a
 * commit is pushed only where it says that one open pull of the
 * account signed in here has that branch of that repository as its
 * head, and that the branch is not the repository's default one. A
 * push that replaces goes only by a lease: the line names the head
 * the asker last read, and nothing is pushed where the host holds
 * another. One that replaces nothing is refused by git itself where
 * it would.
 *
 * The bundle is unpacked in a folder of its own, beside the few
 * commits of the host's it leans on, fetched by their names; the
 * person's checkouts are never touched. Every pass and refusal is one
 * line of this machine's record.
 */

import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { isRecord } from "../../../../internal/record.ts";
import type { Exec } from "../../../exec/index.ts";
import { lineFrom, PUSH_ACT, type PushLine, pushedWritten } from "./push.ts";
import { ENDS } from "./wire.ts";

/** How a run ended: its answer, or the code and the line it ends with. */
export type PushEnded =
	| { readonly out: string }
	| { readonly code: number; readonly why: string };

/** What the program is given on the machine it runs on. */
export interface PushDeps {
	readonly exec: Exec;
	/** Keeps one line of the record, or throws where it can't. */
	readonly record: (line: Record<string, unknown>) => void;
	/** An empty folder of this run's own, removed by whoever made it. */
	readonly folder: string;
	/** Where the repository is fetched from and pushed to. */
	readonly address?: (host: string, owner: string, repo: string) => string;
	/** Settings git is given before its verb, as how it signs in. */
	readonly settings?: readonly string[];
	readonly now?: () => Date;
}

/** How the words are written, said where they are in no shape. */
const SHAPE =
	"its words are --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE, the page a branch's, as https://HOST/OWNER/NAME/tree/BRANCH";

/** A repository the row names: one, or every one of an owner's. */
const ROW_REPO = /^[a-z0-9_.-]+\/(?:[a-z0-9_.-]+|\*)$/;

/**
 * What the host is asked of how a pull is to merge. Its list of pulls
 * does not say whether one stands in a merge queue.
 */
const MERGING =
	"query($owner:String!,$name:String!,$number:Int!){repository(owner:$owner,name:$name){pullRequest(number:$number){isInMergeQueue autoMergeRequest{enabledAt}}}}";

/** A branch's page: a host, an owner, a repository and a branch's name. */
const BRANCH_PAGE =
	/^https:\/\/([a-z0-9.-]+)\/([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+)\/tree\/([A-Za-z0-9_][A-Za-z0-9_./-]*)$/;

/** What a branch's name may not hold, though each letter of it may stand. */
const NO_BRANCH = /\.\.|\/\/|\/$|\.lock$|\/\./;

/** An owner or a repository that is a step in a path, not a name. */
export const NO_NAME = /^\.\.?$/;

/** The most a line is, before the bundle. */
const LINE_MOST = 1024;

/** The most of a bundle read for its opening lines. */
const OPENING_MOST = 65_536;

/** The most commits of the host's a bundle may lean on. */
const LEANS_MOST = 64;

/** Git signs in to the host as `gh` does, and by nothing else. */
export const AS_GH = [
	"-c",
	"credential.helper=",
	"-c",
	"credential.helper=!gh auth git-credential",
];

/** What git says where the host holds what a push would drop. */
const HOST_HOLDS_MORE = /\[rejected\]|stale info|fetch first|non-fast-forward/;

/** The words read: the row's, then the branch's page last. */
type Asked =
	| {
			readonly ok: true;
			readonly page: string;
			readonly host: string;
			readonly owner: string;
			readonly repo: string;
			readonly branch: string;
	  }
	| { readonly ok: false; readonly why: string };

/** The hosts and the repositories a row names. */
export interface Row {
	readonly hosts: readonly string[];
	readonly repos: readonly string[];
}

/**
 * A row's words read, `--host NAME` and `--repo OWNER/NAME` in any
 * order, or nothing where they are in no shape or name no host.
 */
export function rowOf(rows: readonly string[]): Row | undefined {
	const hosts: string[] = [];
	const repos: string[] = [];
	for (let at = 0; at < rows.length; at += 2) {
		const value = rows[at + 1]?.toLowerCase();
		if (rows[at] === "--host" && value) hosts.push(value);
		else if (rows[at] === "--repo" && value && ROW_REPO.test(value)) {
			repos.push(value);
		} else return undefined;
	}
	return hosts.length === 0 ? undefined : { hosts, repos };
}

/**
 * Why `row` lets nothing through for `owner/repo` on `host`, `does`
 * ending the sentence, or nothing where it does: the host is listed,
 * and so is the repository where the row names any. With none named,
 * every repository on a listed host goes.
 */
export function unlistedBy(
	row: Row,
	host: string,
	owner: string,
	repo: string,
	does: string,
): string | undefined {
	if (!row.hosts.includes(host)) {
		return `${host} is not on this machine's list of hosts ${does}`;
	}
	const named = [`${owner}/${repo}`, `${owner}/*`].map((name) =>
		name.toLowerCase(),
	);
	return row.repos.length === 0 ||
		row.repos.some((listed) => named.includes(listed))
		? undefined
		: `${owner}/${repo} is not on this machine's list of repositories ${does}`;
}

/** The words read, held to the hosts and repositories the row lists. */
export function pushAsked(words: readonly string[]): Asked {
	const row = rowOf(words.slice(0, -1));
	const page = words.at(-1) ?? "";
	const [, host, owner, repo, branch] = BRANCH_PAGE.exec(page) ?? [];
	if (
		row === undefined ||
		host === undefined ||
		owner === undefined ||
		repo === undefined ||
		branch === undefined ||
		NO_BRANCH.test(branch) ||
		NO_NAME.test(owner) ||
		NO_NAME.test(repo)
	) {
		return { ok: false, why: SHAPE };
	}
	const why = unlistedBy(
		row,
		host,
		owner,
		repo,
		"a branch is pushed to for another machine",
	);
	return why === undefined
		? { ok: true, page, host, owner, repo, branch }
		: { ok: false, why };
}

/** What a bundle says it carries: the one branch, and what it leans on. */
interface Carried {
	readonly head: string;
	readonly leans: readonly string[];
}

/**
 * What `bundle` opens by saying, or why it is no bundle of the one
 * branch `ref` at the commit `head`.
 */
export function carriedBy(
	bundle: Uint8Array,
	ref: string,
	head: string,
): Carried | { readonly unread: string } {
	const opening = Buffer.from(bundle.subarray(0, OPENING_MOST)).toString(
		"latin1",
	);
	const ends = opening.indexOf("\n\n");
	const lines = ends < 0 ? [] : opening.slice(0, ends).split("\n");
	if (!/^# v[23] git bundle$/.test(lines[0] ?? "")) {
		return { unread: "what follows the line is no bundle of git's" };
	}
	const leans: string[] = [];
	const heads: string[] = [];
	for (const line of lines.slice(1)) {
		if (line.startsWith("@")) continue;
		const lean = /^-([0-9a-f]{40})(?: |$)/.exec(line)?.[1];
		if (lean !== undefined) leans.push(lean);
		else heads.push(line);
	}
	if (heads.length !== 1 || heads[0] !== `${head} ${ref}`) {
		return {
			unread: `the bundle carries ${heads.join(", ") || "nothing"}, not ${ref} alone at ${head}`,
		};
	}
	return leans.length > LEANS_MOST
		? { unread: `the bundle leans on more than ${LEANS_MOST} commits` }
		: { head, leans };
}

/** What `gh api` answered, as JSON, or the line it failed with. */
async function api(exec: Exec, route: string[]): Promise<unknown> {
	const ran = await exec("gh", ["api", ...route]);
	if (ran.code !== 0) {
		throw new Error(
			`the host did not answer ${route.at(-1) ?? ""}: ${`${ran.stderr} ${ran.stdout}`.replace(/\s+/g, " ").trim()}`,
		);
	}
	return JSON.parse(ran.stdout);
}

/** A text `value` holds under `key`, or nothing. */
function text(value: unknown, key: string): string | undefined {
	const held = isRecord(value) ? value[key] : undefined;
	return typeof held === "string" && held !== "" ? held : undefined;
}

/** The pull the host says the branch is the head of, or why none. */
async function pullOf(
	exec: Exec,
	ask: Asked & { ok: true },
): Promise<
	{ readonly number: number; readonly head: string } | { readonly held: string }
> {
	const slug = `${ask.owner}/${ask.repo}`;
	const [viewer, repository, pulls] = await Promise.all([
		api(exec, ["user"]),
		api(exec, [`repos/${slug}`]),
		api(exec, [
			"-X",
			"GET",
			"-f",
			"state=open",
			"-f",
			`head=${ask.owner}:${ask.branch}`,
			"-f",
			"per_page=100",
			`repos/${slug}/pulls`,
		]),
	]);
	const login = text(viewer, "login");
	if (text(repository, "default_branch") === ask.branch) {
		return {
			held: `${ask.branch} is the default branch of ${slug}, and no default branch is pushed to for another machine`,
		};
	}
	const own = (Array.isArray(pulls) ? pulls : []).filter((pull) => {
		const head = isRecord(pull) ? pull.head : undefined;
		const from = isRecord(head) ? head.repo : undefined;
		return (
			login !== undefined &&
			text(isRecord(pull) ? pull.user : undefined, "login")?.toLowerCase() ===
				login.toLowerCase() &&
			text(head, "ref") === ask.branch &&
			text(from, "full_name")?.toLowerCase() === slug.toLowerCase()
		);
	});
	const [pull] = own;
	const number = isRecord(pull) ? pull.number : undefined;
	const head = text(isRecord(pull) ? pull.head : undefined, "sha");
	if (own.length !== 1 || typeof number !== "number" || head === undefined) {
		return {
			held: `the host says ${own.length} open pulls of ${login ?? "the account signed in here"} have ${ask.branch} of ${slug} as their head, and a branch is pushed to for another machine only where it says one`,
		};
	}
	const merging = await mergingOf(exec, ask, number);
	return merging === undefined ? { number, head } : { held: merging };
}

/**
 * Why a push to the pull could reach the default branch with nobody
 * reading it, from how the host says it is to merge, or nothing where
 * the host says it is not. A host that does not say is no answer, and
 * throws.
 */
async function mergingOf(
	exec: Exec,
	ask: Asked & { ok: true },
	number: number,
): Promise<string | undefined> {
	const said = await api(exec, [
		"graphql",
		"-f",
		`query=${MERGING}`,
		"-f",
		`owner=${ask.owner}`,
		"-f",
		`name=${ask.repo}`,
		"-F",
		`number=${number}`,
	]);
	const data = isRecord(said) ? said.data : undefined;
	const repository = isRecord(data) ? data.repository : undefined;
	const pull = isRecord(repository) ? repository.pullRequest : undefined;
	if (!isRecord(pull) || typeof pull.isInMergeQueue !== "boolean") {
		throw new Error(
			`the host did not say how pull ${number} of ${ask.owner}/${ask.repo} is to merge`,
		);
	}
	const how = pull.isInMergeQueue
		? "stands in a merge queue"
		: pull.autoMergeRequest == null
			? undefined
			: "is set to merge itself";
	return how === undefined
		? undefined
		: `the host says pull ${number} of ${ask.owner}/${ask.repo} ${how}, so a push to it could reach the default branch with no new read; take that off the pull first`;
}

/** What git said, both streams, on one line. */
export function said(ran: { stdout: string; stderr: string }): string {
	return `${ran.stderr} ${ran.stdout}`.replace(/\s+/g, " ").trim();
}

/** The bundle unpacked beside what it leans on, then the commit pushed. */
async function carried(
	deps: PushDeps,
	ask: Asked & { ok: true },
	line: PushLine,
	bundle: Uint8Array,
	leans: readonly string[],
	host: string,
): Promise<{ readonly code: number; readonly why: string } | undefined> {
	const { exec, folder } = deps;
	const store = join(folder, "store");
	const file = join(folder, "push.bundle");
	const address = (deps.address ?? ((h, o, r) => `https://${h}/${o}/${r}.git`))(
		ask.host,
		ask.owner,
		ask.repo,
	);
	const git = (...args: string[]) =>
		exec("git", ["-C", store, ...(deps.settings ?? AS_GH), ...args]);
	const failed = (what: string, ran: { stdout: string; stderr: string }) => ({
		code: ENDS.failed,
		why: `${what}: ${said(ran)}`,
	});
	const made = await exec("git", ["init", "--bare", "-q", store]);
	if (made.code !== 0) return failed("git made no folder to unpack in", made);
	await writeFile(file, bundle, { mode: 0o600 });
	// What the bundle leans on, and the host's head, by their names: a
	// push that replaces nothing is judged against that head by git.
	const wanted = [...new Set([host, ...leans])];
	const leant = await git(
		"fetch",
		"-q",
		"--no-tags",
		"--depth=1",
		address,
		...wanted.map((commit, at) => `${commit}:refs/home/leans/${at}`),
	);
	if (leant.code !== 0) {
		return failed("the host gave no commit the bundle leans on", leant);
	}
	// Each object is checked as it is unpacked: the bundle is another
	// machine's bytes.
	const unpacked = await git(
		"-c",
		"fetch.fsckObjects=true",
		"fetch",
		"-q",
		"--no-tags",
		file,
		`refs/heads/${ask.branch}:refs/home/pushed`,
	);
	if (unpacked.code !== 0) {
		return {
			code: ENDS.shape,
			why: `the bundle did not unpack: ${said(unpacked)}`,
		};
	}
	const pushed = await git(
		"push",
		"--porcelain",
		...(line.replace
			? [`--force-with-lease=refs/heads/${ask.branch}:${line.old ?? ""}`]
			: []),
		address,
		`${line.head}:refs/heads/${ask.branch}`,
	);
	if (pushed.code === 0) return undefined;
	return HOST_HOLDS_MORE.test(said(pushed))
		? {
				code: ENDS.moved,
				why: `the host holds commits on ${ask.branch} that the push would drop: ${said(pushed)}`,
			}
		: failed(`the host took no push of ${ask.branch}`, pushed);
}

/** The line and the bundle `input` holds, or why it holds neither. */
function fed(
	input: Uint8Array,
): { line: PushLine; bundle: Uint8Array } | { unread: string } {
	const ends = input.subarray(0, LINE_MOST).indexOf(0x0a);
	const line =
		ends < 0
			? undefined
			: lineFrom(Buffer.from(input.subarray(0, ends)).toString("utf8"));
	return line === undefined
		? {
				unread:
					"what was fed opens with no line naming the commit pushed, the head last read and whether it replaces",
			}
		: { line, bundle: input.subarray(ends + 1) };
}

/** The push judged from what the host says, and made where it may be. */
async function judged(
	deps: PushDeps,
	ask: Asked & { ok: true },
	input: Uint8Array,
): Promise<PushEnded & { readonly pull?: number }> {
	const read = fed(input);
	if ("unread" in read) return { code: ENDS.shape, why: read.unread };
	const { line, bundle } = read;
	const carries = carriedBy(bundle, `refs/heads/${ask.branch}`, line.head);
	if ("unread" in carries) return { code: ENDS.shape, why: carries.unread };
	const pull = await pullOf(deps.exec, ask);
	if ("held" in pull) return { code: ENDS.held, why: pull.held };
	const answer = (already: boolean) => ({
		out: pushedWritten({ head: line.head, pull: pull.number, already }),
		pull: pull.number,
	});
	if (pull.head === line.head) return answer(true);
	if (line.replace && line.old === undefined) {
		return {
			code: ENDS.shape,
			why: "a push that replaces names the head it last read, and this one names none",
		};
	}
	if (line.old !== undefined && line.old !== pull.head) {
		return {
			code: ENDS.moved,
			why: `the host holds ${ask.branch} at ${pull.head}, and the push names ${line.old} as the head it last read`,
			pull: pull.number,
		};
	}
	const refused = await carried(
		deps,
		ask,
		line,
		bundle,
		carries.leans,
		pull.head,
	);
	return refused === undefined
		? answer(false)
		: { ...refused, pull: pull.number };
}

/**
 * Do what the program is asked by `words` and what it was fed: push
 * the commit where the host's own word lets it go, and say how it
 * ended.
 */
export async function pushAtHome(
	deps: PushDeps,
	words: readonly string[],
	input: Uint8Array,
): Promise<PushEnded> {
	const ask = pushAsked(words);
	let ended: PushEnded & { readonly pull?: number };
	if (!ask.ok) {
		ended = { code: ENDS.shape, why: ask.why };
	} else {
		try {
			ended = await judged(deps, ask, input);
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			ended = { code: ENDS.failed, why };
		}
	}
	deps.record({
		at: (deps.now?.() ?? new Date()).toISOString(),
		act: PUSH_ACT,
		page: words.at(-1) ?? "",
		bytes: input.length,
		...(ended.pull === undefined ? {} : { pull: ended.pull }),
		...("out" in ended
			? { ended: 0, answered: ended.out.trim() }
			: { ended: ended.code, why: ended.why }),
	});
	return ended;
}
