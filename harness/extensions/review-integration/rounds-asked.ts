/**
 * Asking the machines named for the rounds each holds on a change,
 * before the own-council gate refuses it.
 *
 * The gate (reviewed-first.ts) asks this machine's ledger, then the
 * mirrors under runs-from. Nothing in the harness filled a mirror, and
 * on 17 December nothing outside it did either. So where this
 * machine's ledger holds no council for a hosted change, each machine
 * the `review` section's `roundsFrom` names is asked through this
 * machine's node for the ledgers it holds on the change
 * (`lib/core/review/ask/rounds-there.ts` says what is asked and what
 * comes back), and each is laid in that machine's mirror, where the
 * gate then reads it as it reads any mirror. A round ended on
 * another machine counts here at the next ask, with no timer between.
 *
 * `roundsFrom` names machines, and `*` in it stands for every machine
 * the node lists, since a machine made for a day has a name no
 * setting can hold. They are asked at once, so the gate waits one
 * machine's bound however many there are.
 *
 * What is laid is trusted as a mirror is, which is as this machine's
 * own ledger is: the machine asked, anything there that can write its
 * ledger, and the nodes between. Only a machine this machine's own
 * configuration names, or its node lists, is asked, and of its answer
 * only a ledger of the change asked of, or of a round that read its
 * head, is laid.
 *
 * A change with no page (a range not yet proposed) is asked of no
 * machine: an act takes one word, an address, and a range has none.
 * Nor does a strict session ask, whose word its own node refuses.
 */

import { randomUUID } from "node:crypto";
import { mkdir, rename, writeFile } from "node:fs/promises";
import { join } from "node:path";
import {
	ANSWER_MOST_BYTES,
	ledgersOf,
	ROUNDS_ACT,
	wordFor,
} from "../../lib/core/review/ask/rounds-there.ts";
import { fileFor } from "../../lib/core/review/ask/store.ts";
import { EVERY_MACHINE } from "../../lib/core/review/config.ts";
import {
	isMachineName,
	thisMachine,
} from "../../lib/internal/machine/machine.ts";
import {
	machineNames,
	machinesListed,
	mycelium,
	type NodeRan,
} from "../../lib/internal/machine/node.ts";
import { SANDBOX_VARIABLE } from "../../lib/internal/sandbox/sandbox.ts";
import { loadReviewConfig } from "./config.ts";
import { mirroredRunsDir } from "./engine.ts";

/** How long one machine may take to answer for a change's rounds. */
const ASK_WALL_MS = 20_000;

/** The most of another machine's line a refusal quotes. */
const QUOTE_MOST = 200;

/** How many machines a refusal names one by one before it counts them. */
const NAMED_MOST = 3;

/** What the node's own line opens with, which a quote of it leaves out. */
const NODE_OPENS = /^mycelium(?: act)?: /;

/** The road from this machine to the machines whose rounds count here. */
export interface RoundsRoad {
	/** The machines to ask, by name. */
	machines(): Promise<readonly string[]>;
	/** Run `mycelium` with `words`, and say how it ended. */
	acts(words: readonly string[]): Promise<NodeRan>;
}

/**
 * This machine's road: the machines its `review` section names, and
 * for `*` each its node lists, itself left out, asked through its
 * node; none for a strict session.
 */
function ownRoad(env: NodeJS.ProcessEnv = process.env): RoundsRoad {
	return {
		machines: async () => {
			if (env[SANDBOX_VARIABLE]?.trim() === "strict") return [];
			const named = (await loadReviewConfig()).config.roundsFrom ?? [];
			const listed = named.includes(EVERY_MACHINE)
				? machineNames((await machinesListed(ASK_WALL_MS)) ?? "")
				: [];
			const here = thisMachine(env);
			return [...named, ...listed].filter(
				(name) => name !== EVERY_MACHINE && name !== here,
			);
		},
		acts: (words) =>
			mycelium(words, {
				wallMs: ASK_WALL_MS,
				mostBytes: ANSWER_MOST_BYTES + 64 * 1024,
			}),
	};
}

/** One line of another machine's words, short enough to quote. */
function quoted(said: string): string {
	const line = said.trim().replace(NODE_OPENS, "").replace(/\s+/g, " ");
	return line.length <= QUOTE_MOST
		? line
		: `${line.slice(0, QUOTE_MOST - 3)}...`;
}

/** Lay `ledger` whole as `machine`'s ledger `file`, beside the mirrors. */
async function laid(machine: string, file: string, ledger: unknown) {
	const folder = join(mirroredRunsDir(), machine);
	await mkdir(folder, { recursive: true });
	// Written beside and renamed over, as a ledger's own writes are, so
	// a gate reading the mirror meanwhile sees the old file or the new.
	const pending = join(folder, `${file}.${randomUUID()}.tmp`);
	// In the form the store writes its own, so a ledger reads the same
	// on both machines.
	await writeFile(pending, JSON.stringify(ledger, null, 2), "utf8");
	await rename(pending, join(folder, file));
}

/** What came of asking one machine: what was laid of its answer, and what went wrong. */
interface Came {
	readonly laid?: string;
	readonly trouble?: string;
}

/**
 * Ask `machine` for the ledgers that answer `word`, lay each, and say
 * what came of it; neither where it holds none.
 */
async function askedOf(
	road: RoundsRoad,
	machine: string,
	word: string,
): Promise<Came> {
	if (!isMachineName(machine)) {
		return { trouble: `${machine} is no machine's name` };
	}
	const ran = await road.acts(["act", ROUNDS_ACT, "--on", machine, "--", word]);
	if (ran.code !== 0) {
		const why = quoted(ran.stderr) || `it ended ${ran.code ?? "by a signal"}`;
		return { trouble: `${machine} couldn't be asked ("${why}")` };
	}
	if (ran.stdout.trim() === "") return {};
	const { ledgers, refused } = ledgersOf(ran.stdout, word);
	const unlaid = [...refused];
	const lain: string[] = [];
	for (const { change, ledger } of ledgers) {
		try {
			await laid(machine, fileFor(change), ledger);
			lain.push(change.label);
		} catch (error) {
			unlaid.push(error instanceof Error ? error.message : String(error));
		}
	}
	return {
		...(lain.length > 0
			? {
					laid: `${machine}'s ledger of ${listed(lain)} was laid in its mirror here`,
				}
			: {}),
		...(unlaid.length > 0
			? {
					trouble: `${machine}'s answer wasn't laid whole (${unlaid.join(", ")})`,
				}
			: {}),
	};
}

/**
 * Ask each machine named for the ledgers it holds on the change at
 * `page`, whose head commit is `head` where known, lay each answer in
 * that machine's mirror, and say what came of it as one sentence, or
 * nothing where no machine was asked: no page, or no machine named.
 * Each ledger laid is said; of the machines that gave trouble the
 * first few are said and the rest counted, as those that hold none
 * are, since `*` may ask dozens. A test gives the `road`; left out,
 * it is this machine's own.
 */
export async function roundsAsked(
	page: string | undefined,
	head?: string,
	road: RoundsRoad = ownRoad(),
): Promise<string | undefined> {
	if (page === undefined) return undefined;
	const word = wordFor(page, head);
	const machines = [...new Set(await road.machines())];
	if (machines.length === 0) return undefined;
	const came = await Promise.all(
		machines.map((machine) => askedOf(road, machine, word)),
	);
	const none = machines.filter(
		(_, at) => came[at]?.laid === undefined && came[at]?.trouble === undefined,
	);
	const trouble = came.flatMap((one) => one.trouble ?? []);
	const said = [
		...came.flatMap((one) => one.laid ?? []),
		...trouble.slice(0, NAMED_MOST),
		...(trouble.length > NAMED_MOST
			? [`${trouble.length - NAMED_MOST} more gave no ledger either`]
			: []),
		...(none.length > 0
			? [`${counted(none)} ${none.length === 1 ? "holds" : "hold"} none`]
			: []),
	];
	return `Asked ${counted(machines)} for the rounds each holds on this change: ${said.join("; ")}.`;
}

/** Machines by name where few, and by their count where many. */
function counted(machines: readonly string[]): string {
	return machines.length <= NAMED_MOST
		? listed(machines)
		: `${machines.length} machines`;
}

/** Names as a sentence lists them: `a`, `a and b`, `a, b and c`. */
function listed(names: readonly string[]): string {
	const last = names.at(-1) ?? "";
	return names.length < 2
		? last
		: `${names.slice(0, -1).join(", ")} and ${last}`;
}
