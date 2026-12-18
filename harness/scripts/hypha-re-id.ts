/**
 * Give every ended hypha this machine keeps its new long id, `HYPH-`
 * where it was `QEST-`, with its day and tag kept, once.
 *
 * Joel, 16 December 2026: "we will want to re-id our quests into the
 * new vernacular, same with associated documents as part of this".
 * A record's folder takes the new id as its name, and every file of
 * the record that reads as text says it: the README, each document,
 * the Journey and the attachments. A hypha's tag, the name a session
 * types, is as it was, and the tool finds a record by its old long id
 * through that tag.
 *
 * Only an ended hypha moves, and each machine moves its own copy. The
 * node shares a record between machines by its id, so a folder renamed
 * under a live share reads there as every file deleted, on every
 * machine sharing it; an ended record is shared no longer. So a record
 * the node still shares is left, as is one a session is still on, one
 * still growing, and one that a record left behind names in its front
 * matter. A scratch folder an ended record still keeps is renamed
 * after it. The share carrying a rename of a growing hypha is the
 * node's to build (G2E0EI, 16 December 2026).
 *
 * Run it bare for what it would do. It writes only where this
 * machine's node says it reads a hypha's id under `HYPH-`, since a
 * node that doesn't passes a renamed record over: the node says
 * `takes_hyph` of its own machine in `mycelium machines`, from what
 * its own build reads, and no hand vouches for it. Where the node
 * keeps its shares it finds itself when it runs as the node's account:
 * the `shared` folder of each realm's mycelium state folder there. On
 * a machine whose node runs as another account, as a cloud machine's
 * does, that folder is closed to it, so it asks the node of each
 * record (`mycelium hyphae show`, whose answer says `shared`). Where
 * the node says no such word it is told the folders (`--shared DIR`,
 * once a realm), or that the machine runs no node (`--no-node`), which
 * asks none. Keep the printout: it is the record of what moved.
 *
 * Nothing of a pass undoes a move, so a run that writes first keeps
 * each record it is about to move whole, as it stands, in a folder of
 * its own under the one named (`--backup DIR`), reads every file of
 * the copy against the record, and then moves those records and no
 * other. `--only ID` holds a run to one record, so the first on a
 * machine can be read back before the rest move. A hypha the
 * machine's configuration names by its old id (the files
 * `hyphae-named-REALM` of the account's mycelium configuration, one
 * `ID<tab>where` a line) is left, since no pass reaches the file that
 * names it.
 *
 *   node scripts/hypha-re-id.ts [--shared DIR]... [--no-node]
 *     [--only ID] [--write --backup DIR]
 */

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { homedir, hostname } from "node:os";
import { join } from "node:path";
import { everyRealmsDir, sharedQuestsRoot } from "../lib/internal/paths.ts";
import { newIdOf } from "../lib/internal/quest/re-id/mentions.ts";
import {
	formatPass,
	reIdPass,
	reIdPassKept,
} from "../lib/internal/quest/re-id/pass.ts";
import { questsSessionsAreOn } from "../lib/internal/quest/sessions/loaded.ts";
import {
	cacheWorkspacesRoot,
	questWorkspacesRoot,
} from "../lib/internal/quest/workspace/workspace-root.ts";
import { nodesMycelium } from "../lib/mesh/nodes-program.ts";
import { count } from "../lib/ui/count.ts";

const USAGE =
	"Usage: node scripts/hypha-re-id.ts [--shared DIR]... [--no-node] [--only ID] [--write --backup DIR]";

const NO_BACKUP =
	"Nothing is renamed: no folder was named to keep each record whole in before it moves. Name one that outlives this session with --backup DIR, then run it again.";

/** How long the node is given to list its machines or its hyphae. */
const LIST_MS = 20_000;

/** How long the node is given to say one record. */
const SHOW_MS = 10_000;

const NODE_UNSAID =
	"Nothing is renamed: this machine's node doesn't say it reads a hypha's id under HYPH (no takes_hyph of this machine in `mycelium machines`), and a node that doesn't passes a renamed record over.";

/** What the command line asked, or why it can't be done as asked. */
export interface Asked {
	readonly write: boolean;
	readonly shared: readonly string[];
	/** Whether the machine was said to run no node, so none is asked. */
	readonly noNode: boolean;
	/**
	 * Whether the node is asked of each record whether it shares it,
	 * as where no folder of its shares is at hand and the node says.
	 */
	readonly askNode: boolean;
	/** The one record the run is held to, by its old id. */
	readonly only?: string;
	/** The folder each record about to move is kept whole under. */
	readonly backup?: string;
	readonly refused?: string;
}

/**
 * The folders a node running as this account keeps its shares in, one
 * a realm, under the state home `state`: the first realm's is
 * `mycelium/shared` and each other realm's is `mycelium/REALM/shared`.
 * Only the ones that are there are given, so an account no node runs
 * as gives none.
 */
export function nodesShares(state: string): string[] {
	const kept = join(state, "mycelium");
	let realms: string[] = [];
	try {
		realms = readdirSync(kept, { withFileTypes: true })
			.filter((entry) => entry.isDirectory() && entry.name !== "shared")
			.map((entry) => join(kept, entry.name, "shared"))
			.sort();
	} catch {
		return [];
	}
	return [join(kept, "shared"), ...realms].filter((dir) => existsSync(dir));
}

/**
 * The stores of hyphae this machine keeps, each once: the one its
 * sessions share with the node where it has one, as a cloud machine
 * does, then each realm's own. A cloud machine's sessions keep their
 * hyphae in the shared store alone, so a pass over the realms' folders
 * would find none of them.
 */
export function storesOf(
	shared: string | undefined,
	realms: readonly string[],
): string[] {
	const own = realms.map((dir) => join(dir, "quests"));
	return [...new Set(shared === undefined ? own : [shared, ...own])];
}

/** The state home of the account this runs as. */
function stateHome(): string {
	return process.env.XDG_STATE_HOME || join(homedir(), ".local", "state");
}

/**
 * Read the command line's words. Where they name no folder of the
 * node's shares, the ones `found` under this account are taken, and
 * where none is found the node is asked, if it says (`nodeSays`)
 * which records it shares.
 */
export function asked(
	args: readonly string[],
	found: readonly string[] = [],
	nodeSays = false,
): Asked {
	const none = { noNode: false, askNode: false };
	const named: string[] = [];
	const flags = new Set<string>();
	const said: { only?: string; backup?: string } = {};
	for (let at = 0; at < args.length; at += 1) {
		const word = args[at] ?? "";
		const next = args[at + 1];
		if (word === "--shared" && next !== undefined) named.push(next);
		else if (word === "--backup" && next !== undefined) said.backup = next;
		else if (word === "--only" && newIdOf(next ?? "") !== undefined)
			said.only = next;
		else if (["--write", "--no-node"].includes(word)) {
			flags.add(word);
			continue;
		} else return { write: false, shared: named, ...none, refused: USAGE };
		at += 1;
	}
	const write = flags.has("--write");
	const noNode = flags.has("--no-node");
	if (noNode && named.length > 0)
		return { write, shared: named, noNode, askNode: false, refused: USAGE };
	const shared = named.length > 0 || noNode ? named : [...found];
	const askNode = shared.length === 0 && !noNode && nodeSays;
	if (write && said.backup === undefined)
		return { write, shared, noNode, askNode, refused: NO_BACKUP };
	if (write && shared.length === 0 && !noNode && !nodeSays)
		return {
			write,
			shared,
			noNode,
			askNode,
			refused:
				"Nothing is renamed: this account's state folder holds no folder of a node's shares and this machine's node doesn't say which records it shares, so name the folder the node keeps with --shared, once a realm, or say --no-node on a machine that runs none.",
		};
	return { write, shared, noNode, askNode, ...said };
}

/**
 * The hyphae the account's mycelium configuration under `config`
 * names by their whole ids, each with where it names it, and the
 * files that said so: every `hyphae-named-REALM` there, one
 * `ID<tab>where` a line. An account with no such file names none.
 */
export function namedIn(config: string): {
	named: Map<string, string>;
	files: string[];
} {
	const dir = join(config, "mycelium");
	const named = new Map<string, string>();
	let files: string[] = [];
	try {
		files = readdirSync(dir)
			.filter((name) => name.startsWith("hyphae-named-"))
			.sort()
			.map((name) => join(dir, name));
	} catch {
		return { named, files };
	}
	for (const file of files)
		for (const line of readFileSync(file, "utf8").split("\n")) {
			const [id, where] = line.split("\t");
			if (id !== undefined && id !== "" && !named.has(id))
				named.set(id, where ?? file);
		}
	return { named, files };
}

/** The configuration home of the account this runs as. */
function configHome(): string {
	return process.env.XDG_CONFIG_HOME || join(homedir(), ".config");
}

/** This instant as a folder's name: its day and time in UTC, to the second. */
function stamp(): string {
	return new Date()
		.toISOString()
		.replace(/[-:]/gu, "")
		.replace(/\.\d+Z$/u, "Z");
}

/**
 * Whether the node's list of its hyphae says, of any, whether it
 * shares it. A node from before the word says it of none, and what
 * such a node shares can't be asked of it.
 */
export function nodeSaysShares(listed: string | undefined): boolean {
	if (listed === undefined) return false;
	try {
		const records: unknown = JSON.parse(listed)?.records;
		return (
			Array.isArray(records) &&
			records.some((record) => typeof record?.shared === "boolean")
		);
	} catch {
		return false;
	}
}

/**
 * Whether the node's answer of one record says the node shares it
 * still. Only a plain `false`, of a record this machine's node keeps
 * itself, says it shares it no longer. No answer, no word, any other
 * word, and an answer another machine's node gave (it carries `from`)
 * are all read as shared, since a record renamed under a share reads
 * on every machine sharing it as deleted.
 */
export function nodeSharesStill(shown: string | undefined): boolean {
	if (shown === undefined) return true;
	try {
		const said = JSON.parse(shown);
		const here = (said?.from ?? null) === null;
		return !(here && said?.record?.shared === false);
	} catch {
		return true;
	}
}

/**
 * Whether the node's list of machines says the machine `host` reads a
 * hypha's id under `HYPH-`: its `takes_hyph` is `true`. A list that
 * can't be read, one that names no such machine, and a machine that
 * says nothing or any other word are all a no, as a node from before
 * the word says nothing.
 */
export function nodeTakesHyph(listed: string | undefined, host: string) {
	if (listed === undefined) return false;
	let machines: unknown;
	try {
		machines = JSON.parse(listed)?.Ok?.Machines;
	} catch {
		return false;
	}
	if (!Array.isArray(machines)) return false;
	const short = host.split(".")[0];
	return machines.some(
		(machine) =>
			(machine?.name === host || machine?.name === short) &&
			machine?.takes_hyph === true,
	);
}

/** What this machine's node answers `words` as JSON, or undefined where it answers nothing. */
function nodeSaid(words: readonly string[], ms: number): string | undefined {
	try {
		return execFileSync(nodesMycelium(), [...words, "-o", "json"], {
			encoding: "utf8",
			maxBuffer: 64 * 1024 * 1024,
			stdio: ["ignore", "pipe", "ignore"],
			timeout: ms,
		});
	} catch {
		return undefined;
	}
}

/** What this machine's node lists of its machines. */
function machinesListed(): string | undefined {
	return nodeSaid(["machines"], LIST_MS);
}

/** Whether this machine's node says it still shares the record `id`. */
function nodeShares(id: string): boolean {
	return nodeSharesStill(nodeSaid(["hyphae", "show", id], SHOW_MS));
}

async function main(): Promise<void> {
	const said = asked(
		process.argv.slice(2),
		nodesShares(stateHome()),
		nodeSaysShares(nodeSaid(["hyphae", "list"], LIST_MS)),
	);
	if (said.refused !== undefined) {
		console.error(said.refused);
		process.exit(2);
	}
	if (
		said.write &&
		!said.noNode &&
		!nodeTakesHyph(machinesListed(), hostname())
	) {
		console.error(NODE_UNSAID);
		process.exit(2);
	}
	// The printout is the record, so it says which shares it held to.
	for (const dir of said.shared)
		console.log(`A record the node shares is read from ${dir}.`);
	if (said.askNode)
		console.log("A record the node shares is asked of this machine's node.");
	const registries = everyRealmsDir("state", "quest-workflow").map((dir) =>
		join(dir, "sessions"),
	);
	const sessionsOn = await questsSessionsAreOn(registries);
	// A scratch folder an ended record still keeps is renamed after it.
	const beside = [...new Set([questWorkspacesRoot(), cacheWorkspacesRoot()])];
	const stores = storesOf(
		sharedQuestsRoot(),
		everyRealmsDir("data", "quest-workflow"),
	);
	const { named, files } = namedIn(configHome());
	for (const file of files)
		console.log(
			`A hypha this machine's configuration names by its id is read from ${file}.`,
		);
	const kept = said.backup === undefined ? undefined : stamp();
	for (const [at, root] of stores.entries()) {
		const asks = {
			root,
			sessionsOn,
			beside,
			shared: said.shared,
			...(said.askNode ? { nodeShares } : {}),
			named,
		};
		const one = said.only === undefined ? {} : { only: new Set([said.only]) };
		if (!said.write || said.backup === undefined || kept === undefined) {
			const would = reIdPass({ ...asks, ...one, write: false });
			process.stdout.write(formatPass(root, would));
			continue;
		}
		const { said: did, whole } = reIdPassKept(
			{ ...asks, ...one },
			join(said.backup, `${kept}-${at + 1}`),
		);
		if (whole !== undefined && "differs" in whole) {
			console.error(
				`Nothing under ${root} is renamed: the copy kept of ${whole.differs} reads other than the record, which something is still writing. Run it again once nothing writes there.`,
			);
			process.exit(3);
		}
		if (whole !== undefined)
			console.log(
				`${whole.at}: ${count(whole.records, "record")} kept whole in ${count(whole.files, "file")}, each read back the same.`,
			);
		process.stdout.write(formatPass(root, did));
	}
	if (!said.write) console.log("Nothing was renamed; --write does it.");
}

if (import.meta.main) {
	await main();
}
