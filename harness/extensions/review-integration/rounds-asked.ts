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
 * What is laid is trusted as a mirror is, which is as this machine's
 * own ledger is: the machine asked, anything there that can write its
 * ledger, and the nodes between. Only a machine this machine's own
 * configuration names is asked, and of its answer only a ledger of
 * the change asked of, or of a round that read its head, is laid.
 *
 * A change with no page (a range not yet proposed) is asked of no
 * machine: an act takes one word, an address, and a range has none.
 * Nor does a strict session ask, whose word its own node refuses.
 */

import { execFile } from "node:child_process";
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
import {
	isMachineName,
	thisMachine,
} from "../../lib/internal/machine/machine.ts";
import { SANDBOX_VARIABLE } from "../../lib/internal/sandbox/sandbox.ts";
import { loadReviewConfig } from "./config.ts";
import { mirroredRunsDir } from "./engine.ts";

/** How long one machine may take to answer for a change's rounds. */
const ASK_WALL_MS = 20_000;

/** The most of another machine's line a refusal quotes. */
const QUOTE_MOST = 200;

/** What the node's own line opens with, which a quote of it leaves out. */
const NODE_OPENS = /^mycelium(?: act)?: /;

/** How a run of `mycelium` ended, and what it wrote. */
interface Ran {
	/** Its exit code, or nothing where a signal ended it. */
	readonly code: number | null;
	readonly stdout: string;
	readonly stderr: string;
}

/** The road from this machine to the machines whose rounds count here. */
export interface RoundsRoad {
	/** The machines to ask, by name. */
	machines(): Promise<readonly string[]>;
	/** Run `mycelium` with `words`, and say how it ended. */
	acts(words: readonly string[]): Promise<Ran>;
}

/** Run `mycelium` with `words` from the root, and say how it ended. */
function mycelium(words: readonly string[]): Promise<Ran> {
	return new Promise((answer) => {
		execFile(
			"mycelium",
			[...words],
			{
				// From the root, as lib/mesh runs it, since a session's
				// folder may be a tree a sweep has taken.
				cwd: "/",
				encoding: "utf8",
				maxBuffer: ANSWER_MOST_BYTES + 64 * 1024,
				timeout: ASK_WALL_MS,
			},
			(error, stdout, stderr) => {
				if (error === null) return answer({ code: 0, stdout, stderr });
				const code = typeof error.code === "number" ? error.code : null;
				answer({
					code,
					stdout,
					stderr: code === null ? `${stderr}${error.message}` : stderr,
				});
			},
		);
	});
}

/**
 * This machine's road: the machines its `review` section names, itself
 * left out, asked through its node; none for a strict session.
 */
function ownRoad(env: NodeJS.ProcessEnv = process.env): RoundsRoad {
	return {
		machines: async () => {
			if (env[SANDBOX_VARIABLE]?.trim() === "strict") return [];
			const { config } = await loadReviewConfig();
			const here = thisMachine(env);
			return (config.roundsFrom ?? []).filter((name) => name !== here);
		},
		acts: mycelium,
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

/** Ask `machine` for the ledgers that answer `word`, and say what came of it. */
async function askedOf(
	road: RoundsRoad,
	machine: string,
	word: string,
): Promise<string> {
	if (!isMachineName(machine)) return `${machine} is no machine's name`;
	const ran = await road.acts(["act", ROUNDS_ACT, "--on", machine, "--", word]);
	if (ran.code !== 0) {
		return `${machine} couldn't be asked ("${quoted(ran.stderr) || `it ended ${ran.code ?? "by a signal"}`}")`;
	}
	if (ran.stdout.trim() === "") return `${machine} holds none`;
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
	return [
		...(lain.length > 0
			? [`${machine}'s ledger of ${listed(lain)} was laid in its mirror here`]
			: []),
		...(unlaid.length > 0
			? [`${machine}'s answer wasn't laid whole (${unlaid.join(", ")})`]
			: []),
	].join(", and ");
}

/**
 * Ask each machine named for the ledgers it holds on the change at
 * `page`, whose head commit is `head` where known, lay each answer in
 * that machine's mirror, and say what came of it as one sentence, or
 * nothing where no machine was asked: no page, or no machine named.
 * A test gives the `road`; left out, it is this machine's own.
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
	const said = await Promise.all(
		machines.map((machine) => askedOf(road, machine, word)),
	);
	return `Asked ${listed(machines)} for the rounds each holds on this change: ${said.join("; ")}.`;
}

/** Names as a sentence lists them: `a`, `a and b`, `a, b and c`. */
function listed(names: readonly string[]): string {
	const last = names.at(-1) ?? "";
	return names.length < 2
		? last
		: `${names.slice(0, -1).join(", ")} and ${last}`;
}
