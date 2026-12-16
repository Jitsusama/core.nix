/**
 * A quest holder says on its claims why they may leave a tree out, so
 * an asker inside a host takes no tree that only a claim would have
 * kept: the sweep outside the hosts refuses to run for as much.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { answerTreeClaims } from "../../../../extensions/quest-workflow/claims.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../../lib/core/work/index.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import { readme } from "../../../lib/internal/quest/support/discovery-tree.ts";
import { installTestHost } from "../../../support/session-host.ts";

let root: string;

beforeEach(() => {
	clearDiscoveryCache();
	root = mkdtempSync(join(tmpdir(), "claims-unread-"));
});

afterEach(() => {
	clearDiscoveryCache();
	rmSync(root, { recursive: true, force: true });
});

/** Writes quest `id` into the quests root with `text` as its README. */
function quest(id: string, text: string): void {
	mkdirSync(join(root, id), { recursive: true });
	writeFileSync(join(root, id, "README.md"), text);
}

/** What a holder answers an asker that hears only its last walk. */
function asked(): TreeClaims {
	const events = createEventBus();
	answerTreeClaims({ events } as never, root);
	const claims: TreeClaims = { paths: [], untilSpent: [], idleMayTake: [] };
	events.emit(WORK_TREE_CLAIMS, claims);
	return claims;
}

describe("why a hypha holder's claims may leave a tree out", () => {
	it("is nothing where every hypha of a store it has walked reads", () => {
		quest("QEST-20260731-AAAAAA", readme("active", "QEST-20260731-AAAAAA"));
		discoverQuests(root);

		expect(asked().unread).toBeUndefined();
	});

	it("is a hypha left out of the reading, as one whose README won't parse", () => {
		quest("QEST-20260731-AAAAAA", readme("active", "QEST-20260731-AAAAAA"));
		quest("QEST-20260731-BBBBBB", "---\nid: QEST-20260731-BBBBBB\n");
		discoverQuests(root);

		expect(asked().unread).toBe(
			"a hypha was left out of the reading of the hyphae",
		);
	});

	it("is a store a host hasn't walked, whose hyphae are in no claim it answers at once", () => {
		quest("QEST-20260731-AAAAAA", readme("active", "QEST-20260731-AAAAAA"));
		const host = installTestHost();

		try {
			expect(asked().unread).toBe(
				"a store of hyphae is unread by this session",
			);
		} finally {
			host.dispose();
		}
	});
});
