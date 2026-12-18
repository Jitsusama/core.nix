/**
 * The first hypha a session makes names the cell that sprouted it
 * where its sprout's opening stands bare as its log's first line.
 *
 * A sprout's words stand under the start's header now. A log begun
 * before they did holds the opening under none, and where no start
 * kept covers it the line read as one the person typed: the hypha
 * named them as its asker before the node or the seed that names the
 * cell was read, and closed only on their word.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pendingWords } from "../../../../extensions/quest-workflow/lifecycle.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

const AT = 1_796_763_809_000;
const HASH = "a".repeat(64);

/** What a node answers of a kept start the cell CELL42 asked. */
const CELL_ASKED = JSON.stringify({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: { cell: "CELL42" },
			at: AT + 40,
			asked_of: { address: "CELL42", at: AT, words: HASH, joined: 0 },
		},
	},
});

/** How a cell's sprout opened a session before its words took a header. */
const SPROUTED =
	'The cell CELL42 sprouted this session from its words: "mend the far gate".';

/** Who a hypha's README says asked for it, or nothing where it says none. */
const askerIn = (path: string) =>
	/^asker: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

aHomeEachCase("bare-opening-");
useStandInNode();

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "bare-opening-hyphae-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	seededWith(undefined);
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** Hand this start the sprout's seed `seed`, as its launch hints hold one. */
function seededWith(seed: object | undefined) {
	const words = pendingWords({} as Parameters<typeof pendingWords>[0]);
	words.hints =
		seed === undefined
			? {}
			: { sprout: JSON.stringify({ v: 1, words: "tea", id: "S1", ...seed }) };
}

/**
 * The asker of the hypha a session makes whose log holds `lines`,
 * after `first` has written to that log what a case wants there.
 */
const askerOfTheHyphaMadeOver = async (
	lines: readonly string[],
	first: (log: SessionManager) => void = () => {},
) => {
	const { ctx, act } = theirSession(root, lines, true);
	first(ctx.sessionManager as SessionManager);
	const made = succeeded(await act({ action: "create", title: "Calm" }));
	return askerIn((made.details as { path: string }).path);
};

describe("the hypha made by a session whose log opens on a cell's sprout, bare", () => {
	// Read as a line the person typed, the opening gave a cell's work
	// to them at birth, before the node was asked who asked.
	it("names the cell its node says asked, a start kept since that handed nothing", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
		await node(() => [CELL_ASKED]);

		const asker = await askerOfTheHyphaMadeOver([SPROUTED], (log) =>
			log.appendCustomEntry("session-start-handed", {
				files: false,
				later: [],
			}),
		);

		expect(asker).toBe("CELL42");
	});

	// With no node to doubt it, the opening read as a line the person
	// typed, and the seed was never read.
	it("names the cell its seed says on a machine with no node to ask", async () => {
		seededWith({ from: "tern02" });

		expect(await askerOfTheHyphaMadeOver([SPROUTED])).toBe("TERN02");
	});

	it("names the person where a line of theirs stands after the opening, whatever its seed says", async () => {
		seededWith({ from: "TERN02" });

		const asker = await askerOfTheHyphaMadeOver([SPROUTED, "make it so"]);

		expect(asker).toBe("person");
	});
});
