/**
 * A close through the tool ends the branch it closed, and a reopen
 * puts it back.
 *
 * A closed change's branch stood on its remote as a merged one's did
 * until the merge learned to end its own: nobody came for it. A closed
 * change's commits are on no trunk, so the branch goes only where the
 * change's host keeps them under a ref of its own. These drive both
 * acts through the tool against real git and a remote beside the
 * checkout.
 */

import { rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type AuthoringCapabilities,
	type Change,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { packageConfigPath, stateDir } from "../../../../lib/internal/paths.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	MERGES_ONLY,
	signedInAs,
	stubProvider,
	unused,
} from "../../../support/stub-provider.ts";
import {
	BRANCH,
	git,
	type Offered,
	offered,
	PLAIN_FORGE,
	proposedHere,
	remoteBesideCheckout,
	scratchUnder,
	settingsName,
	stands,
	tidyChange,
} from "../../support/forge-beside-checkout.ts";

// Each case runs some twenty real git commands, more than the default
// five seconds allow on a busy machine.
vi.setConfig({ testTimeout: 20_000 });

/** Where the forge here keeps a change's head, whatever its branch does. */
const KEPT = "refs/pull/7/head";

const CAN_CLOSE: AuthoringCapabilities = {
	...MERGES_ONLY,
	close: true,
	reopen: true,
	merge: false,
	endsMergedBranch: true,
};

let root: string;
let origin: string;
let checkout: string;
let head: string;

beforeEach(() => {
	({ root, origin, checkout, head } = remoteBesideCheckout("close-ends-"));
	git("--git-dir", origin, "update-ref", KEPT, head);
});

afterEach(() => {
	clearReviewProviders();
	clearTargetBindings();
	rmSync(root, { recursive: true, force: true });
	rmSync(ownChangesBeside(stateDir("looks")), { recursive: true, force: true });
	rmSync(packageConfigPath(), { force: true });
});

/** What a forge here does beyond closing and opening one change. */
interface Forge {
	/** It says a change's branch is not the tool's to end. */
	readonly endsNone?: true;
	/** It keeps a change's head under no ref of its own. */
	readonly keepsNone?: true;
	/** It fails when asked which ref it keeps. */
	readonly keptThrows?: true;
	/** It keeps a change's head itself, under no ref the remote shows. */
	readonly keepsHead?: true;
	/** It refuses to open a change again, whatever its branch. */
	readonly opensNone?: true;
	/** Where the change stands at first; open, unless said. */
	readonly state?: Change["state"];
}

/**
 * A forge with one change, open until closed. It keeps the change's
 * head under a ref of the change's own, and opens a closed change
 * again only where its branch is on the remote, as a real forge does;
 * `opened` counts the times it was asked to.
 */
function forge(more: Forge = {}) {
	let state: Change["state"] = more.state ?? "open";
	const seen = { opened: 0 };
	const provider = stubProvider({
		...PLAIN_FORGE,
		capabilities: {
			authoring: {
				...CAN_CLOSE,
				...(more.endsNone ? { endsMergedBranch: false } : {}),
				...(more.keepsHead ? { keepsClosedHead: true } : {}),
			},
		},
		facets: {
			conversation: signedInAs("somebody"),
			changes: {
				fetch: async () => tidyChange(head, state),
				diff: unused("diff a change"),
				list: async () => [],
			},
			authoring: {
				propose: unused("propose a change"),
				edit: unused("edit a change"),
				merge: unused("merge a change"),
				close: async () => {
					state = "closed";
				},
				reopen: async () => {
					seen.opened += 1;
					if (more.opensNone) {
						throw new Error("HTTP 403: reopening is not allowed here");
					}
					if (!stands(origin, `refs/heads/${BRANCH}`)) {
						throw new Error("HTTP 422: the branch was deleted");
					}
					state = "open";
				},
				...(more.keepsNone || more.keepsHead
					? {}
					: { keptHead: () => keptBy(more) }),
			},
		},
	});
	return { provider, seen };
}

/** The ref the forge says it keeps, or its failing to say. */
function keptBy(more: Forge): string {
	if (more.keptThrows) throw new Error("the forge's kept ref is not known");
	return KEPT;
}

/** Close or reopen the change through the tool, from the checkout. */
function did(action: "close" | "reopen"): Promise<Offered> {
	return offered({ action, repo: checkout });
}

/** A folder that is no repository, to ask an act from. */
const scratch = (): string => scratchUnder(root);

describe("a change closed or opened again from a folder that is no checkout of its repository", () => {
	it("loses its branch on origin by a checkout the machine's settings name", async () => {
		proposedHere();
		registerReviewProvider(forge().provider);
		settingsName(checkout);

		const { said, details } = await offered({
			action: "close",
			repo: scratch(),
		});

		expect(said).toContain(
			`Its branch ${BRANCH} (${head.slice(0, 12)}) went from origin, which keeps its commits under ${KEPT}`,
		);
		expect(details).toMatchObject({ branchEnded: { remote: true } });
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(false);
	});

	it("has its branch put back by that checkout before it is opened again", async () => {
		proposedHere();
		const { provider, seen } = forge();
		registerReviewProvider(provider);
		settingsName(checkout);
		await offered({ action: "close", repo: scratch() });

		const { said } = await offered({ action: "reopen", repo: scratch() });

		expect(said).toContain(
			`Its branch ${BRANCH} was put back on origin at ${head.slice(0, 12)}, from ${KEPT}.`,
		);
		expect(seen.opened, "asked once, and not refused").toBe(1);
		expect(git("-C", origin, "rev-parse", `refs/heads/${BRANCH}`)).toBe(head);
	});

	it("keeps its branch where the settings name a checkout of another repository, and says why the folder won't do", async () => {
		proposedHere();
		registerReviewProvider(forge().provider);
		const other = join(root, "other");
		git("init", "-q", other);
		git("-C", other, "remote", "add", "origin", join(root, "acme", "skiff"));
		settingsName(other);

		const { said } = await offered({ action: "close", repo: scratch() });

		expect(said).toContain("acme/tern#7 closed.");
		expect(said).toContain(
			`Its branch ${BRANCH} stays, since the checkout's origin couldn't be read (`,
		);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});
});

describe("a change closed from a checkout of its repository, where the settings name another", () => {
	it("has its branch ended in the checkout the close was asked in", async () => {
		proposedHere();
		registerReviewProvider(forge().provider);
		// A second checkout, which has no branch of the change's name.
		const second = join(root, "second");
		git("clone", "-q", origin, second);
		settingsName(second);

		const { said } = await did("close");

		// Only a checkout that has the branch is told its own stays.
		expect(said).toContain(
			"This checkout's own stays, since nothing merged it.",
		);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(false);
	});
});

describe("closing a change through the tool", () => {
	it("takes its branch from origin, keeps the checkout's own, and says so in the answer", async () => {
		proposedHere();
		registerReviewProvider(forge().provider);

		const { said, details } = await did("close");

		expect(said).toContain("acme/tern#7 closed.");
		expect(said).toContain(
			`Its branch ${BRANCH} (${head.slice(0, 12)}) went from origin, which keeps its commits under ${KEPT}; a reopen through this tool puts it back. This checkout's own stays, since nothing merged it.`,
		);
		expect(details).toMatchObject({
			branchEnded: { remote: true, local: false },
		});
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(false);
		expect(stands(origin, KEPT), "what the forge keeps").toBe(true);
		expect(stands(checkout, `refs/heads/${BRANCH}`), "local").toBe(true);
	});

	it("leaves the branch of a change no tool here put up, and says why", async () => {
		registerReviewProvider(forge().provider);

		const { said } = await did("close");

		expect(said).toContain("acme/tern#7 closed.");
		expect(said).toContain(
			`Its branch ${BRANCH} stays, since no record on this machine says a tool here put the change up.`,
		);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});

	it("leaves the branch where the forge keeps a closed change's commits under no ref of its own", async () => {
		proposedHere();
		registerReviewProvider(forge({ keepsNone: true }).provider);

		const { said } = await did("close");

		expect(said).toContain(
			`Its branch ${BRANCH} stays, since its host keeps a closed change's commits under no ref of its own, and nothing merged them.`,
		);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});

	it("ends nothing, and says nothing of it, where the forge says a branch is not the tool's to end", async () => {
		proposedHere();
		registerReviewProvider(forge({ endsNone: true }).provider);

		const { said, details } = await did("close");

		expect(said).toContain("acme/tern#7 closed.");
		expect(said).not.toContain("Its branch");
		expect(details).not.toHaveProperty("branchEnded");
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});
});

describe("a change whose forge keeps its head itself, under no ref the remote shows", () => {
	it("loses its branch on origin as it closes, with no ref of the forge's read", async () => {
		proposedHere();
		git("--git-dir", origin, "update-ref", "-d", KEPT);
		registerReviewProvider(forge({ keepsHead: true }).provider);

		const { said, details } = await did("close");

		expect(said).toContain("acme/tern#7 closed.");
		expect(said).toContain(
			`Its branch ${BRANCH} (${head.slice(0, 12)}) went from origin, whose host keeps the head it closed at; a reopen through this tool puts it back. This checkout's own stays, since nothing merged it.`,
		);
		expect(details).toMatchObject({
			branchEnded: { remote: true, local: false },
		});
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(false);
	});

	it("has its branch put back from that head before it is opened again", async () => {
		proposedHere();
		git("--git-dir", origin, "update-ref", "-d", KEPT);
		const { provider, seen } = forge({ keepsHead: true });
		registerReviewProvider(provider);
		await did("close");

		const { said } = await did("reopen");

		expect(said).toContain("acme/tern#7 reopened.");
		expect(said).toContain(
			`Its branch ${BRANCH} was put back on origin at ${head.slice(0, 12)}, from the head its host keeps.`,
		);
		expect(seen.opened, "asked once, and not refused").toBe(1);
		expect(git("-C", origin, "rev-parse", `refs/heads/${BRANCH}`)).toBe(head);
	});

	it("keeps its branch where the forge says neither a ref nor that it keeps the head", async () => {
		proposedHere();
		git("--git-dir", origin, "update-ref", "-d", KEPT);
		registerReviewProvider(forge({ keepsNone: true }).provider);

		const { said } = await did("close");

		expect(said).toContain(`Its branch ${BRANCH} stays, since `);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});
});

describe("closing a change whose forge can't say the ref it keeps", () => {
	it("closes all the same, and the branch stays", async () => {
		proposedHere();
		registerReviewProvider(forge({ keptThrows: true }).provider);

		const { said } = await did("close");

		expect(said).toContain("acme/tern#7 closed.");
		expect(said).toContain(`Its branch ${BRANCH} stays, since `);
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(true);
	});
});

describe("opening a closed change again through the tool", () => {
	it("puts its branch back on origin first, since its forge opens none whose branch is gone", async () => {
		proposedHere();
		const { provider, seen } = forge();
		registerReviewProvider(provider);
		await did("close");

		const { said } = await did("reopen");

		expect(said).toContain("acme/tern#7 reopened.");
		expect(said).toContain(
			`Its branch ${BRANCH} was put back on origin at ${head.slice(0, 12)}, from ${KEPT}.`,
		);
		expect(seen.opened, "asked once, and not refused").toBe(1);
		expect(git("-C", origin, "rev-parse", `refs/heads/${BRANCH}`)).toBe(head);
	});

	it("puts back no branch of a change that is not closed, as one that merged", async () => {
		proposedHere();
		registerReviewProvider(forge({ state: "merged" }).provider);
		// The merge's own ending took it, and what merged is on the trunk.
		git("--git-dir", origin, "update-ref", "-d", `refs/heads/${BRANCH}`);

		const { said } = await did("reopen");

		expect(said).not.toContain("was put back on origin");
		expect(stands(origin, `refs/heads/${BRANCH}`), "remote").toBe(false);
	});

	it("says what became of the branch where the forge then refuses to open the change", async () => {
		proposedHere();
		registerReviewProvider(forge({ opensNone: true }).provider);
		await did("close");

		const { said } = await did("reopen");

		expect(said).toContain("reopening is not allowed here");
		expect(said).toContain(
			`Its branch ${BRANCH} was put back on origin at ${head.slice(0, 12)}, from ${KEPT}.`,
		);
	});

	it("says nothing of a branch that never went", async () => {
		registerReviewProvider(forge().provider);
		await did("close");

		const { said } = await did("reopen");

		expect(said).toContain("acme/tern#7 reopened.");
		expect(said).not.toContain("Its branch");
	});
});
