/**
 * Say whether laying this checkout costs every running session its
 * cache, and why, before it is laid.
 *
 * A session restarted onto a new harness reads its cache only where
 * its next request leads as its last did. On 16 December 2026 two lays
 * on one cloud machine changed what leads it, one by hiding a tool and
 * one by asking for the cache to be kept an hour, and 45 of 45 first
 * calls after them missed their cache, which nobody knew until the
 * logs were read. This asks before the lay: it begins a session on the
 * tree a ref names, restarts it on the checkout as it stands, each in
 * a pi of its own against a provider standing on this machine
 * (`lib/internal/cache/restart-probe.ts`), and sets the last request
 * before the restart against the first after
 * (`lib/internal/cache/lay-cost.ts`).
 *
 * Run it from the package root (Node strips the types):
 *
 *   pnpm lay-cost [--from <ref>] [--pi <entry>] [package-root]
 *
 * The ref is `origin/main` unless `--from` names another: what the
 * running sessions were laid from, as this checkout last fetched it,
 * so fetch first, and name the commit a room runs where it is behind
 * main. The pi is the checkout's own unless
 * `--pi` names an entry script. It loads the whole package twice, from
 * ten seconds to a minute and a half on a cloud machine by how busy it
 * is, so no gate runs it: a
 * writer runs it by name for a change to what a request leads with.
 *
 * What it can't see, and says with every answer: the tools a session
 * loads after its first turn and what an extension does only to a
 * long conversation, since the session weighed has had one turn; what
 * a machine's sessions are told under `PI_` names, which neither pi is
 * given, so the package's own choices show; the models a machine
 * configures outside the package; and a pi the lay brings with it,
 * since both trees run the one pi and the checkout's dependencies,
 * which it says where the lockfile differs from the ref's.
 *
 * Exits 0 where a running session keeps its cache, 1 where the lay
 * costs it, and 2 where nothing could be weighed: a ref git can't
 * read, a checkout with no pi installed, a pi that loaded less than
 * the package, refused its prompt or never settled, or two requests
 * that are none. A pass is never said for what was not read.
 */

import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { layCost, sayLayCost } from "../lib/internal/cache/lay-cost.ts";
import { sentAcrossRestart } from "../lib/internal/cache/restart-probe.ts";
import { tidyTree } from "../lib/internal/files/remove-tree.ts";
import { checkoutPi, type PiToRun } from "../lib/internal/reload/load-check.ts";

/** The ref running sessions are taken to be laid from. */
const LAID_FROM = "origin/main";

/** The file that decides which pi and dependencies a lay brings. */
const BRINGS = "pnpm-lock.yaml";

/** What no answer covers, said with each. */
const NOT_WEIGHED =
	"Not weighed: the tools a session loads after its first turn, what an extension does only to a long conversation, and what a machine's sessions are told under PI_ names.";

/** What the command line asked for. */
interface Asked {
	readonly root: string;
	readonly ref: string;
	readonly pi?: string;
}

/** Read `--from <ref>`, `--pi <entry>` and the package root. */
function asked(args: readonly string[]): Asked {
	const named = new Map<string, string>();
	const rest: string[] = [];
	for (let at = 0; at < args.length; at++) {
		const arg = args[at] ?? "";
		if (arg === "--from" || arg === "--pi") named.set(arg, args[++at] ?? "");
		else rest.push(arg);
	}
	return {
		root: resolve(rest[0] ?? "."),
		ref: named.get("--from") || LAID_FROM,
		pi: named.get("--pi"),
	};
}

/** What git answers in `root`, or nothing where it refuses. */
function git(root: string, ...args: string[]): string | undefined {
	try {
		return execFileSync("git", ["-C", root, ...args], {
			encoding: "utf8",
			stdio: ["ignore", "pipe", "ignore"],
		}).trim();
	} catch {
		return undefined;
	}
}

/**
 * Lay the package as `ref` holds it into `into`, with the checkout's
 * installed dependencies beside it. False where git hands over no tree.
 * Asked in the package's folder, git archives that folder alone, so a
 * package that is a folder of its repository is laid as one at its top.
 */
function layTree(root: string, ref: string, into: string): boolean {
	const packed = join(into, "tree.tar");
	const laid = join(into, "tree");
	if (git(root, "archive", "--format=tar", "-o", packed, ref) === undefined) {
		return false;
	}
	mkdirSync(laid);
	execFileSync("tar", ["-xf", packed, "-C", laid]);
	const installed = join(root, "node_modules");
	if (existsSync(installed)) symlinkSync(installed, join(laid, "node_modules"));
	return true;
}

/** Whether the checkout brings another pi or other dependencies than `ref`. */
function bringsOther(root: string, ref: string): boolean {
	return git(root, "diff", "--quiet", ref, "--", BRINGS) === undefined;
}

/** The pi `entry` names, or the checkout's own, or nothing where it has none. */
function piToRun(root: string, entry: string | undefined): PiToRun | undefined {
	if (entry) return { node: process.execPath, entry: resolve(entry) };
	try {
		return checkoutPi(root);
	} catch {
		// No install to read a pi from: said by the caller, with what to do.
		return undefined;
	}
}

async function weigh(): Promise<number> {
	const { root, ref, pi: entry } = asked(process.argv.slice(2));
	const commit = git(
		root,
		"rev-parse",
		"--short",
		"--verify",
		`${ref}^{commit}`,
	);
	if (commit === undefined) {
		console.log(`Nothing was weighed: git names no tree ${ref} in ${root}.`);
		return 2;
	}
	const scratch = mkdtempSync(join(tmpdir(), "lay-cost-"));
	try {
		if (!layTree(root, ref, scratch)) {
			console.log(`Nothing was weighed: git names no tree ${ref} in ${root}.`);
			return 2;
		}
		const pi = piToRun(root, entry);
		if (pi === undefined) {
			console.log(
				`Nothing was weighed: ${root} has no pi installed. Run pnpm install there, or name one with --pi.`,
			);
			return 2;
		}
		const sent = await sentAcrossRestart(pi, {
			from: join(scratch, "tree"),
			to: root,
		});
		if ("problem" in sent) {
			console.log(`Nothing was weighed: ${sent.problem}.`);
			return 2;
		}
		const cost = layCost(sent.before, sent.after);
		if (cost.unread) {
			console.log(`Nothing was weighed: ${cost.unread}.`);
			return 2;
		}
		console.log(
			`A session begun on ${ref} (${commit}) and restarted on ${root} as it stands, each in a pi of its own:`,
		);
		console.log(sayLayCost(cost));
		console.log(NOT_WEIGHED);
		if (bringsOther(root, ref)) {
			console.log(
				`Nor a new pi: ${BRINGS} differs from ${ref}'s, and both sessions ran this checkout's pi and dependencies.`,
			);
		}
		return cost.reasons.length > 0 ? 1 : 0;
	} finally {
		tidyTree(scratch);
	}
}

/** The check's end, with a check that could not run never read as a cost. */
async function main(): Promise<number> {
	try {
		return await weigh();
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		console.log(`Nothing was weighed: ${why}.`);
		return 2;
	}
}

process.exitCode = await main();
