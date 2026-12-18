/**
 * A snapshot's commit fetched by the machine that made this one,
 * where the repository's host refuses this machine by its address.
 *
 * A snapshot is cut from a checkout this machine keeps, and where the
 * checkout lacks the commit it is fetched. A machine the host refuses
 * can fetch nothing, so until now a session on one could read no
 * commit of such a repository. Here the session's node is asked for
 * the act `commit-carry` on the machine that made this one, with the
 * commit's page as its one word. That machine fetches the commit with
 * its own sign-in (`snapshot-at-home.ts`) and its node sends the
 * bundle here, into this session's hypha's scratch, where it lands
 * only because this side said beforehand that it awaits it.
 *
 * What lands is checked against the bytes and the sum the act
 * answered, then laid in a bare store of the work tool's own, which
 * a snapshot is then cut from as from any checkout. The store is
 * shallow at each commit laid: it holds trees to read, never a
 * history, and no checkout of the person's is touched. A commit the
 * store holds already asks nothing.
 *
 * Git packs a store as a fetch into it ends, and by default goes on
 * with that behind the fetch. Here the fetch waits for it, so a commit
 * said laid lies in a store nothing still writes: one that is cut from,
 * laid in again or removed at once meets no pack half moved.
 */

import {
	appendFile,
	lstat,
	mkdir,
	readdir,
	readFile,
	rm,
	stat,
	writeFile,
} from "node:fs/promises";
import { dirname, join } from "node:path";
import { removeTreeOff } from "../../internal/files/remove-tree.ts";
import type { Exec } from "../exec/index.ts";
import {
	actedAtHome,
	type HomeAct,
	HomeActRefused,
	strictRefusal,
} from "../review/posting/home/acted.ts";
import { repositoryPage } from "../review/posting/home/push.ts";
import type { HomeRoad } from "../web/at-home.ts";
import {
	bundleNamed,
	CARRY_ACT,
	CARRY_MOST_BYTES,
	carriedRef,
	type Handed,
	handedFrom,
	sumOf,
	WHOLE_COMMIT,
} from "./snapshot-at-home.ts";

/** The folder, in the work state folder, that the stores are kept in. */
export const FROM_HOME = "from-home";

/** How long a look for the file waits before the next. */
const LOOK_MS = 2_000;

/** The least time the file is waited for, whatever its size. */
const WAIT_LEAST_MS = 120_000;

/** The slowest a file is taken to cross at, in bytes a second. */
const SLOWEST_BYTES_A_SECOND = 262_144;

/** What a snapshot's ask of the person's own machine is given. */
export interface FromHome {
	readonly exec: Exec;
	readonly road: HomeRoad;
	/** Whether this session is fenced strict, which asks no act. */
	readonly strict: boolean;
	/** This session's hypha's scratch, where a sent file lands; none at no hypha's tip. */
	readonly scratch: string | undefined;
	/** The folder the stores of commits fetched so are kept in. */
	readonly stores: string;
	readonly signal?: AbortSignal;
}

/** How the ask fared: the store that holds the commit, or why none does. */
export type CameHome =
	| { readonly kind: "laid"; readonly store: string; readonly home?: string }
	| { readonly kind: "refused"; readonly reason: string };

/** A refusal that opens by saying why the commit is asked of another machine. */
const refused = (reason: string): CameHome => ({
	kind: "refused",
	reason: `The host refuses this machine by its address, so the commit is fetched by the person's own machine, and ${reason}`,
});

/** Wait `ms`, as a road that names no wait of its own does. */
const waited = (ms: number) =>
	new Promise<void>((resolve) => setTimeout(resolve, ms));

/** Git runs no hook of a store's, whatever lies in its hooks folder. */
const NO_HOOKS = ["-c", "core.hooksPath=/dev/null"];

/**
 * A fetch answers only once the upkeep git starts as it ends is over.
 * Both are given: git since 2.47 reads the first, and an older one,
 * whose upkeep is `gc --auto`, only the second.
 */
const UPKEEP_ENDS_FIRST = [
	"-c",
	"maintenance.autoDetach=false",
	"-c",
	"gc.autoDetach=false",
];

/** The settings `git init --bare` and this file write in a store, and no others. */
const STORE_SETTING =
	/^(\[core\]|\[remote "origin"\]|(repositoryformatversion|filemode|bare|ignorecase|precomposeunicode) = \w+|url = \S+)$/;

/**
 * What the store at `store` holds that the work tool never wrote, or
 * nothing: a hook, or a setting. Git here runs outside every fence,
 * so a store made ahead by a command that may write the folder would
 * otherwise choose a program this session's account runs.
 */
async function strangeIn(store: string): Promise<string | undefined> {
	const hooks = await readdir(join(store, "hooks")).catch(() => []);
	const hook = hooks.find((name) => !name.endsWith(".sample"));
	if (hook !== undefined) return `a hook (hooks/${hook})`;
	const settings = await readFile(join(store, "config"), "utf8").catch(
		() => "",
	);
	const line = settings
		.split("\n")
		.map((one) => one.trim())
		.find((one) => one !== "" && !STORE_SETTING.test(one));
	return line === undefined ? undefined : `a setting (${line})`;
}

/** Whether the bare store at `store` holds `commit`. */
async function holds(
	exec: Exec,
	store: string,
	commit: string,
): Promise<boolean> {
	const ran = await exec("git", [
		"-C",
		store,
		...NO_HOOKS,
		"cat-file",
		"-e",
		`${commit}^{commit}`,
	]);
	return ran.code === 0;
}

/**
 * The file at `path` once it lies there whole, as `handed` says it:
 * nothing while it is short of its bytes, and why it is not the file
 * where it is longer or sums otherwise.
 */
async function landed(
	path: string,
	handed: Handed,
): Promise<"whole" | "short" | { readonly not: string }> {
	const lies = await stat(path).catch(() => undefined);
	if (lies === undefined || lies.size < handed.bytes) return "short";
	if (lies.size > handed.bytes) {
		return {
			not: `it holds ${lies.size} bytes where ${handed.bytes} were said`,
		};
	}
	return (await sumOf(path)) === handed.sha256
		? "whole"
		: { not: "its bytes sum otherwise than was said" };
}

/**
 * The folder among those the file is awaited and lands in that is a
 * link, or nothing where none is. The harness makes none, and one put
 * there would turn what is written and read here to another place.
 */
async function linkAmong(
	folders: readonly string[],
): Promise<string | undefined> {
	for (const folder of folders) {
		const lies = await lstat(folder).catch(() => undefined);
		if (lies?.isSymbolicLink()) return folder;
	}
	return undefined;
}

/** The bundle at `file` laid in `store`, or why it was not. */
async function laid(
	exec: Exec,
	store: string,
	remote: string,
	file: string,
	commit: string,
): Promise<string | undefined> {
	await mkdir(dirname(store), { recursive: true });
	const fresh = (await stat(store).catch(() => undefined)) === undefined;
	const made = fresh
		? await exec("git", ["init", "--bare", "-q", store])
		: undefined;
	if (made !== undefined && made.code !== 0) {
		return `git made no store for it: ${made.stderr.trim()}`;
	}
	const git = (...args: string[]) =>
		exec("git", ["-C", store, ...NO_HOOKS, ...args]);
	await git("config", "remote.origin.url", remote);
	// The commit's parents are not in the bundle, so the store is told
	// the history stops at it, as a shallow fetch would tell it.
	const shallow = join(store, "shallow");
	const before = await readFile(shallow, "utf8").catch(() => "");
	await appendFile(shallow, `${commit}\n`);
	const ref = carriedRef(commit);
	const unpacked = await git(
		...UPKEEP_ENDS_FIRST,
		"-c",
		"fetch.fsckObjects=true",
		"fetch",
		"-q",
		"--no-tags",
		file,
		`${ref}:${ref}`,
	);
	if (unpacked.code === 0) return undefined;
	// A store made for this commit alone goes with it; one that held
	// others is told again where its history stops. Neither failing
	// changes what is said: the bundle did not unpack.
	if (fresh) await removeTreeOff(store).catch(() => undefined);
	else await writeFile(shallow, before).catch(() => undefined);
	return `the bundle did not unpack: ${unpacked.stderr.replace(/\s+/g, " ").trim()}`;
}

/**
 * How a snapshot's commit comes by the person's own machine: asked
 * once this machine's own git was refused by the host.
 */
export function snapshotFromHome(
	deps: FromHome,
): (remote: string, commit: string) => Promise<CameHome> {
	const pause = deps.road.pause ?? waited;
	return async (remote, commit) => {
		const page = repositoryPage(remote);
		if (page === undefined) {
			return refused(
				`${remote} names no repository on a host, as https://HOST/OWNER/NAME does. Name the repository by such a remote.`,
			);
		}
		if (!WHOLE_COMMIT.test(commit)) {
			return refused(
				`${commit} is part of a commit's id, which that machine can't be asked for. Give the commit by its whole id.`,
			);
		}
		const [host = "", owner = "", name = ""] = page.slice(8).split("/");
		const store = join(deps.stores, host, owner, `${name}.git`);
		const strange = await strangeIn(store);
		if (strange !== undefined) {
			return {
				kind: "refused",
				reason: `${store}, the store this machine keeps of commits fetched for it, holds ${strange} that the work tool never wrote, and git would read it outside every fence. Remove that folder, then ask again: its commits are fetched anew.`,
			};
		}
		if (await holds(deps.exec, store, commit)) return { kind: "laid", store };
		const of: HomeAct = {
			act: CARRY_ACT,
			word: `${page}/commit/${commit}`,
			what: `the fetch of ${commit} of ${owner}/${name}`,
			moved: "Ask again.",
		};
		if (deps.strict) {
			return { kind: "refused", reason: strictRefusal(of).message };
		}
		if (deps.scratch === undefined) {
			return refused(
				"what it sends lands in the scratch of the hypha a session extends, and this session extends no hypha. Extend one (hypha extend, or germinate), then ask again.",
			);
		}
		const home = (await deps.road.home(deps.signal))?.split(".")[0];
		const file = bundleNamed(commit);
		const awaited = join(deps.scratch, "awaited", home ?? "", file);
		const lands = join(deps.scratch, "bulk", home ?? "", `${file}.handed`);
		const link = await linkAmong(
			[awaited, lands].flatMap((path) => [
				dirname(dirname(path)),
				dirname(path),
			]),
		);
		if (link !== undefined) {
			return refused(
				`${link}, where what it sends is awaited and lands, is a link to another place, which the work tool never makes. Remove the link, then ask again.`,
			);
		}
		// Two asks of one commit await one file. The second is refused
		// while the first's send goes, and must leave what the first
		// awaits and what lands for it: each ask removes only the awaited
		// file it wrote, and what landed only once its own act answered.
		let wrote = false;
		let answered = false;
		const tidy = () =>
			Promise.all(
				[wrote ? awaited : [], answered ? lands : []]
					.flat()
					.map((path) => rm(path, { force: true })),
			);
		try {
			if (home !== undefined) {
				await mkdir(dirname(awaited), { recursive: true });
				wrote = await writeFile(awaited, `${CARRY_MOST_BYTES}\n`, {
					flag: "wx",
				}).then(
					() => true,
					// Another ask of this commit awaits the file already.
					() => false,
				);
			}
			const acted = await actedAtHome(
				deps.road,
				of,
				(stdout) => handedFrom(stdout)?.commit === commit,
				deps.signal,
			);
			answered = true;
			const handed = handedFrom(acted.stdout);
			if (handed === undefined) return refused("its answer did not read.");
			const looks = Math.ceil(
				(WAIT_LEAST_MS + (handed.bytes / SLOWEST_BYTES_A_SECOND) * 1000) /
					LOOK_MS,
			);
			for (let look = 0; look < looks; look++) {
				const lies = await landed(lands, handed);
				if (lies === "short") {
					await pause(LOOK_MS, deps.signal);
					continue;
				}
				if (lies !== "whole") {
					return refused(
						`what landed is not the file the person's own machine said it handed over: ${lies.not}. Nothing was laid. Ask again.`,
					);
				}
				const not = await laid(deps.exec, store, remote, lands, commit);
				return not === undefined
					? { kind: "laid", store, home: acted.home }
					: refused(`${not}. Nothing was laid. Ask again.`);
			}
			return refused(
				`it fetched the commit (${handed.bytes} bytes), but the file did not land on this machine in the ${Math.round((looks * LOOK_MS) / 1000)} seconds it was waited for. Ask again: the same commit is the same file, and what is sent twice is laid once.`,
			);
		} catch (error) {
			if (error instanceof HomeActRefused) {
				return { kind: "refused", reason: error.message };
			}
			throw error;
		} finally {
			await tidy();
		}
	};
}
