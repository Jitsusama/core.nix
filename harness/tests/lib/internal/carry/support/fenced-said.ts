/**
 * Runs stood in for the ones a carry makes inside its session's
 * fence, saying whatever a fenced command could make them say, the
 * checkout they are asked of and a pack as one writes it: for the
 * tests of what a carry takes of a fenced read and a fenced pack.
 */

import { readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type {
	Fenced,
	FencedLimits,
} from "../../../../../lib/internal/carry/fenced-ran.ts";
import { git } from "../../../../support/git-fixture.ts";
import { bareOrigin, cloneAt, folder } from "./machines.ts";

/** A commit's name, as a pack's line gives one. */
export const HEAD = "a".repeat(40);

/** What a run was asked, and how far it could go. */
interface Asked {
	readonly command: string;
	readonly limits: FencedLimits;
}

/**
 * Runs that answer `wrote` as their standard output and end `code`,
 * as the real ones would: a file made only where the run ended 0.
 */
export function saying(wrote: string | Buffer, code = 0) {
	const asked: Asked[] = [];
	const bytes = Buffer.from(wrote);
	const runs: Fenced = {
		said: async (command, limits) => {
			asked.push({ command, limits });
			return {
				code,
				bytes: bytes.length,
				said: code === 0 ? bytes.toString("utf8") : "",
			};
		},
		into: async (command, file, limits) => {
			asked.push({ command, limits });
			if (code === 0) writeFileSync(file, bytes, { flag: "wx" });
			return { code, bytes: bytes.length };
		},
	};
	return { runs, asked };
}

/** A checkout of its own with a worktree linked to it, in a folder of its own, kept in `made`. */
export async function sideCheckout(made: string[]): Promise<string> {
	const top = await cloneAt(
		await bareOrigin(made),
		join(folder(made, "home"), "projects", "app"),
	);
	await git(
		top,
		"worktree",
		"add",
		"-q",
		join(top, "..", "side"),
		"-b",
		"side",
	);
	return top;
}

/** What a pack's first line says of a tree that holds up. */
export const PACKED = {
	kind: "packed",
	origin: "https://example.com/app.git",
	branch: "topic",
	head: HEAD,
	needs: [],
};

/** A pack as a run writes it: its line, then `bundle`, then `patch`. */
export function pack(
	line: Record<string, unknown>,
	bundle = "",
	patch = "",
): Buffer {
	return Buffer.from(
		`${JSON.stringify({ ...line, bundle: bundle.length, patch: patch.length })}\n${bundle}${patch}`,
	);
}

/** Every file under `dir`, named from it. */
export const filesIn = (dir: string) =>
	readdirSync(dir, { recursive: true, withFileTypes: true })
		.filter((entry) => entry.isFile())
		.map((entry) => entry.name);
