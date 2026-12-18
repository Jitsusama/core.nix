/**
 * The checkout a machine keeps of a repository an ask names by its key
 * alone, and what is said where it keeps none.
 *
 * A key such as `github:owner/repo` spells its remote, and a machine
 * keeps its checkouts in folders its settings name, so an ask that
 * names neither a checkout nor a remote still says enough to cut from:
 * on 17 December five sessions on one cloud machine were each told
 * nothing was known of where such a repository lived, with a checkout
 * of it one folder down, and each paid a turn to name it by hand.
 *
 * A checkout is taken as the repository's only by its origin's URL,
 * read from git's own config without running git: a folder's name
 * proves nothing, and a tree cut from another repository of the same
 * name would be worked in as if it were the one asked for. Nothing is
 * cloned, as the git provider never does unasked; where no checkout is
 * kept the refusal says the clone and the call that then works.
 */

import { lstatSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { withoutCredentials } from "../remote/index.ts";
import type { RepoLocator } from "../review/index.ts";
import type { TreeRequest } from "./tree.ts";

/** A folder a machine's settings name as holding repositories, and how deep. */
export interface RepositoryHome {
	readonly top: string;
	/** How many folders down a repository may sit: 1 for the home's own entries. */
	readonly depth: number;
}

/** The host a key's first word names where it is no host's own name. */
const GITHUB = { word: "github", host: "github.com" } as const;

/** A host's name, which holds a dot: `local`, or a provider's word, is none. */
const HOST = /^(?=.*\.)[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?$/i;

/** One part of a repository's path: plain, no option to git, neither dot part. */
const PART = /^(?!-)(?!\.{1,2}$)[A-Za-z0-9._-]+$/;

/**
 * The remote `key` spells, or nothing where it spells none: GitHub's
 * for `github:owner/repo`, and for a key that opens with a host's own
 * name that host's, as the key of a checkout's origin is written.
 */
export function remoteSpelledBy(key: string): string | undefined {
	const [, word, path] = /^([^:]+):(.+)$/.exec(key) ?? [];
	if (word === undefined || path === undefined) return undefined;
	const host = word === GITHUB.word ? GITHUB.host : word;
	const parts = path.split("/");
	const whole = host === GITHUB.host ? parts.length === 2 : parts.length >= 2;
	if (!HOST.test(host) || !whole || !parts.every((part) => PART.test(part))) {
		return undefined;
	}
	return `https://${host}/${path}.git`;
}

/** A remote written with a scheme: its host, past any user and before any port. */
const WITH_SCHEME =
	/^[a-z][a-z0-9+.-]*:\/\/(?:[^@/]*@)?([^/:]+)(?::\d+)?\/(.+)$/i;

/** A remote written as ssh's `user@host:path`. */
const SCP_STYLE = /^(?:[^@/:]+@)?([^/:]+):(?!\/)(.+)$/;

/**
 * The host and path a remote's URL names, however it is written, or
 * nothing for a path on this machine.
 */
function placeOf(
	remoteUrl: string,
): { host: string; path: string } | undefined {
	const plain = remoteUrl
		.trim()
		.replace(/\/+$/, "")
		.replace(/\.git$/, "");
	const [, host, path] = WITH_SCHEME.exec(plain) ?? SCP_STYLE.exec(plain) ?? [];
	return host && path ? { host: host.toLowerCase(), path } : undefined;
}

/**
 * Which repository a remote's URL names, the same for every way of
 * writing it. GitHub reads an owner and a name in any case, so its
 * are compared lowered.
 */
function repositoryAt(remoteUrl: string): string | undefined {
	const place = placeOf(remoteUrl);
	if (place === undefined) return undefined;
	const { host, path } = place;
	return `${host}/${host === GITHUB.host ? path.toLowerCase() : path}`;
}

/** Whether two remotes' URLs name one repository, however each is written. */
export function namesOneRepository(one: string, other: string): boolean {
	const named = repositoryAt(one);
	return named !== undefined && named === repositoryAt(other);
}

/** What stands at `path`, a link read as itself; nothing where nothing does. */
function kindOf(path: string): "folder" | "file" | "other" | undefined {
	try {
		const found = lstatSync(path, { throwIfNoEntry: false });
		if (found === undefined) return undefined;
		if (found.isDirectory()) return "folder";
		return found.isFile() ? "file" : "other";
	} catch {
		// What can't be looked at is no folder to walk and no repository.
		return "other";
	}
}

/** The names in `folder`, sorted, or none where it can't be read. */
function entriesOf(folder: string): string[] {
	try {
		return readdirSync(folder).sort();
	} catch {
		// A home that is missing or unreadable keeps no checkout to find.
		return [];
	}
}

/** The git folder of a repository at `path`, working or bare, if it is one. */
function gitFolderOf(path: string): string | undefined {
	if (kindOf(join(path, ".git")) === "folder") return join(path, ".git");
	const bare =
		kindOf(join(path, "HEAD")) === "file" &&
		kindOf(join(path, "objects")) === "folder";
	return bare ? path : undefined;
}

/** The URL of the origin remote in the git folder `git`, as its config holds it. */
function originOf(git: string): string | undefined {
	try {
		const origin = readFileSync(join(git, "config"), "utf8")
			.split(/^\[/m)
			.find((section) => section.startsWith('remote "origin"]'));
		return origin?.match(/^\s*url\s*=\s*(\S+)\s*$/m)?.[1];
	} catch {
		// A config that can't be read proves no origin.
		return undefined;
	}
}

/**
 * Each repository below `folder`, as deep as `depth`: its folder and
 * its git folder. A walk stops at a repository, and goes only into
 * plain folders, never a hidden one, a link or another checkout's tree.
 */
function* repositoriesUnder(
	folder: string,
	depth: number,
): Generator<{ path: string; git: string }> {
	for (const entry of entriesOf(folder)) {
		const path = join(folder, entry);
		if (entry.startsWith(".") || kindOf(path) !== "folder") continue;
		const git = gitFolderOf(path);
		if (git !== undefined) yield { path, git };
		else if (depth > 1 && kindOf(join(path, ".git")) === undefined) {
			yield* repositoriesUnder(path, depth - 1);
		}
	}
}

/**
 * The checkout in `homes` whose origin is the repository `remoteUrl`
 * names, the first home's first, or nothing where none is kept.
 */
export function keptCheckoutOf(
	remoteUrl: string,
	homes: readonly RepositoryHome[],
): string | undefined {
	const wanted = repositoryAt(remoteUrl);
	if (wanted === undefined) return undefined;
	for (const { top, depth } of homes) {
		for (const { path, git } of repositoriesUnder(top, depth)) {
			const origin = originOf(git);
			if (origin !== undefined && repositoryAt(origin) === wanted) return path;
		}
	}
	return undefined;
}

/**
 * `repo` with the checkout the machine keeps of it, where the ask
 * named none and its remote, named or spelled by its key, is the
 * origin of one in `homes`; else `repo` as asked. The homes are asked
 * for only where a checkout is looked for.
 */
export function withKeptCheckout(
	repo: RepoLocator,
	homes: () => readonly RepositoryHome[],
): RepoLocator {
	if (repo.localPath) return repo;
	const remote = repo.remoteUrl ?? remoteSpelledBy(repo.key);
	if (remote === undefined) return repo;
	const kept = keptCheckoutOf(remote, homes());
	return kept === undefined ? repo : { ...repo, localPath: kept };
}

/** The call of the work tool that cuts what `request` asks from `checkout`. */
function callFrom(request: TreeRequest, checkout: string): string {
	const at =
		request.intent === "snapshot"
			? [`commit \`${request.commit}\``]
			: [
					`branch \`${request.branch}\``,
					...(request.baseBranch ? [`from \`${request.baseBranch}\``] : []),
				];
	const action = request.intent === "snapshot" ? "snapshot" : "tree";
	return `\`work ${action}\` with repo \`${request.repo.key}\`, ${at.join(", ")}, purpose \`${request.purpose}\` and checkout \`${checkout}\``;
}

/** What stands in for a folder only the session can choose. */
const FOLDER = "FOLDER";

/**
 * Where a clone of `remoteUrl` would go: the first home that stands,
 * under the repository's name, or its owner's and its name where a
 * folder of that name stands there already; nothing where no home
 * stands or both names are taken.
 */
function cloneFolder(
	remoteUrl: string,
	homes: readonly RepositoryHome[],
): string | undefined {
	const home = homes.find(({ top }) => kindOf(top) === "folder");
	const [name, owner] = (placeOf(remoteUrl)?.path ?? "").split("/").reverse();
	if (home === undefined || !name || !owner) return undefined;
	return [name, `${owner}-${name}`]
		.map((folder) => join(home.top, folder))
		.find((path) => kindOf(path) === undefined);
}

/**
 * Which checkout the call's `FOLDER` may be, for a key that spells no
 * remote: one under a home of repositories that stands, since a tree
 * cut from a checkout anywhere else may be one pi's git won't run in.
 * Told only «a checkout of it on this machine», a session named a
 * large repository's bare store, and the whole tree checked out from
 * it was one its commit was refused in. The cut now asks before it
 * checks anything out, which the words say of any other checkout.
 */
function whichCheckout(homes: readonly RepositoryHome[]): string {
	const tops = homes
		.map(({ top }) => top)
		.filter((top) => kindOf(top) === "folder");
	const last = tops.at(-1);
	if (last === undefined) {
		return "on this machine, whose settings name no home of repositories that stands: the work tool cuts a tree from it only where pi's git would run in that tree, and says which before anything is checked out.";
	}
	const named =
		tops.length === 1
			? `${last}, which this machine's settings name as a home of repositories`
			: `${tops.slice(0, -1).join(", ")} or ${last}, which this machine's settings name as homes of repositories`;
	return `under ${named}. From a checkout kept anywhere else the work tool cuts a tree only where pi's git would run in it, and says which before anything is checked out.`;
}

/**
 * Why no tree can be cut for `request`, whose repository has no
 * checkout named or kept in `homes`, ending on what a session can do:
 * the clone and the call that then works where a remote is named or
 * spelled by the key, and the call with a checkout named where none is.
 */
export function unplacedRefusal(
	request: TreeRequest,
	homes: readonly RepositoryHome[],
): string {
	const { key } = request.repo;
	// Named as a remote's URL so the package's watch on a remote said to
	// a person reads the line below: a named remote may hold a token.
	const remoteUrl = request.repo.remoteUrl ?? remoteSpelledBy(key);
	if (remoteUrl === undefined) {
		return `This machine can't tell where ${key} is kept: its key spells no remote, as github:owner/repo does, and the ask named no checkout. Ask ${callFrom(request, FOLDER)}, ${FOLDER} being a checkout of it ${whichCheckout(homes)}`;
	}
	const into = cloneFolder(remoteUrl, homes);
	const clone = `\`git clone ${withoutCredentials(remoteUrl)} ${into ?? FOLDER}\``;
	const where =
		into === undefined ? `, ${FOLDER} being one this session can write` : "";
	return `This machine keeps no checkout of ${key} in the folders its settings name as homes of repositories, and the work tool cuts a tree from a checkout only: it clones none unasked, since a clone can take many minutes. Clone it once, with ${clone}${where}, then ask ${callFrom(request, into ?? FOLDER)}.`;
}
