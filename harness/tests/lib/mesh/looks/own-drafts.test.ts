/**
 * What a retiring quest does with the drafts it proposed: which it
 * closes, which it leaves and why, and what it says of each.
 */

import { chmodSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { clearReviewProviders } from "../../../../lib/core/review/index.ts";
import {
	keepProposed,
	ownerFolder,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	DRAFT_CLOSED_WHY,
	type DraftHost,
	type DraftRead,
	draftHost,
	draftsEndedSaid,
	endOwnDrafts,
} from "../../../../lib/mesh/looks/own-drafts.ts";
import {
	keepStands,
	ownChanges,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { registerDraftProvider } from "../../../support/draft-provider.ts";

/** What a retire says last of the changes it left, as a conclude does. */
const CLOSE_THE_REST =
	"Close what is abandoned with review_offer close, which ends its branch too.";

const QUEST = "QEST-20261201-DRAFT1";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const WRITER = "wren";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "own-drafts-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A pull request's page in a made-up repository. */
function pull(number: number): string {
	return `https://github.com/acme/widgets/pull/${number}`;
}

/** An open draft the signed-in account wrote and nobody else spoke on. */
function draft(over: Partial<DraftRead> = {}): DraftRead {
	return {
		state: "open",
		draft: true,
		author: WRITER,
		signedIn: WRITER,
		voices: [WRITER],
		...over,
	};
}

/** A host that reads each change as `reads` says and keeps what it closed. */
function hostOf(reads: Record<string, DraftRead | undefined>): DraftHost & {
	readonly closed: { url: string; why: string }[];
} {
	const closed: { url: string; why: string }[] = [];
	return {
		closed,
		read: async (url) => reads[url],
		close: async (url, why) => {
			closed.push({ url, why });
		},
	};
}

/** How the quest's record says `url` stands. */
function stands(url: string): string | undefined {
	return ownChanges(dir, QUEST).find((one) => one.url === url)?.stands?.state;
}

describe("the drafts a retiring quest proposed", () => {
	it("closes none and says nothing where it proposed nothing", async () => {
		const host = hostOf({});

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([]);
		expect(draftsEndedSaid(ended)).toBeUndefined();
	});

	it("closes a draft its own account wrote that nobody else spoke on", async () => {
		keepProposed(dir, QUEST, [pull(1)]);
		const host = hostOf({ [pull(1)]: draft() });

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([{ url: pull(1), why: DRAFT_CLOSED_WHY }]);
		expect(stands(pull(1))).toBe("closed");
		expect(draftsEndedSaid(ended)).toBe(
			`Closed 1 draft it proposed, since nothing takes an abandoned quest's draft up: ${pull(1)}. review_offer reopen with its link opens one again.`,
		);
	});

	it("leaves a change that is out of draft, since it may wait on a reviewer", async () => {
		keepProposed(dir, QUEST, [pull(2)]);
		const host = hostOf({ [pull(2)]: draft({ draft: false }) });

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([]);
		expect(draftsEndedSaid(ended)).toBe(
			`Left open 1 change it proposed: ${pull(2)} (it is out of draft, so it may wait on a reviewer). ${CLOSE_THE_REST}`,
		);
	});

	it("leaves a draft another account wrote", async () => {
		keepProposed(dir, QUEST, [pull(3)]);
		const host = hostOf({ [pull(3)]: draft({ author: "heron" }) });

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([]);
		expect(draftsEndedSaid(ended)).toBe(
			`Left open 1 change it proposed: ${pull(3)} (heron wrote it, not the account signed in). ${CLOSE_THE_REST}`,
		);
	});

	it("leaves a draft someone else reviewed or commented on", async () => {
		keepProposed(dir, QUEST, [pull(4)]);
		const host = hostOf({
			[pull(4)]: draft({ voices: [WRITER, "Heron"] }),
		});

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([]);
		expect(draftsEndedSaid(ended)).toBe(
			`Left open 1 change it proposed: ${pull(4)} (Heron reviewed it or commented on it). ${CLOSE_THE_REST}`,
		);
	});

	it("reads an account's name without regard to case", async () => {
		keepProposed(dir, QUEST, [pull(5)]);
		const host = hostOf({
			[pull(5)]: draft({ author: "Wren", voices: ["WREN"] }),
		});

		await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed.map((one) => one.url)).toEqual([pull(5)]);
	});

	it("leaves a draft whose host can't say who is signed in or who spoke", async () => {
		keepProposed(dir, QUEST, [pull(6), pull(7)]);
		const host = hostOf({
			[pull(6)]: draft({ signedIn: undefined }),
			[pull(7)]: draft({ voices: undefined }),
		});

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([]);
		expect(draftsEndedSaid(ended)).toBe(
			`Left open 2 changes it proposed: ${pull(6)} (its host can't say which account is signed in); ${pull(7)} (its host can't say who reviewed it or commented on it). ${CLOSE_THE_REST}`,
		);
	});

	it("asks nothing of a change its record says merged or was closed", async () => {
		keepProposed(dir, QUEST, [pull(8)]);
		const kept = ownChanges(dir, QUEST)[0];
		if (kept === undefined) throw new Error("nothing is kept");
		keepStands(kept, { state: "merged", readAt: NOON - 1, mergedAt: NOON - 1 });
		const asked: string[] = [];
		const host: DraftHost = {
			read: async (url) => {
				asked.push(url);
				return draft();
			},
			close: async () => {},
		};

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(asked).toEqual([]);
		expect(draftsEndedSaid(ended)).toBeUndefined();
	});

	it("keeps that one its host reads as merged or closed is, and says nothing of it", async () => {
		keepProposed(dir, QUEST, [pull(9)]);
		const host = hostOf({ [pull(9)]: draft({ state: "merged" }) });

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(host.closed).toEqual([]);
		expect(stands(pull(9))).toBe("merged");
		expect(draftsEndedSaid(ended)).toBeUndefined();
	});

	it("says a close its host refused, and goes on to the next", async () => {
		keepProposed(dir, QUEST, [pull(10), pull(11)]);
		const closed: string[] = [];
		const host: DraftHost = {
			read: async () => draft(),
			close: async (url) => {
				if (url === pull(10)) throw new Error("its host said 403");
				closed.push(url);
			},
		};

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(closed).toEqual([pull(11)]);
		expect(stands(pull(10))).toBeUndefined();
		expect(draftsEndedSaid(ended)).toBe(
			`Closed 1 draft it proposed, since nothing takes an abandoned quest's draft up: ${pull(11)}. review_offer reopen with its link opens one again. Couldn't close 1: ${pull(10)} (its host said 403). ${CLOSE_THE_REST}`,
		);
	});

	it("says one no host could be read for, and one whose read failed", async () => {
		keepProposed(dir, QUEST, [pull(12), pull(13)]);
		const host: DraftHost = {
			read: async (url) => {
				if (url === pull(13)) throw new Error("its host timed out");
				return undefined;
			},
			close: async () => {},
		};

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(draftsEndedSaid(ended)).toBe(
			`Couldn't close 2: ${pull(12)} (no host here reads it); ${pull(13)} (its host timed out). ${CLOSE_THE_REST}`,
		);
	});

	// One who may read anything reads it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"says a record of what it proposed that can't be read, and closes nothing",
		async () => {
			keepProposed(dir, QUEST, [pull(14)]);
			const folder = ownerFolder(dir, QUEST);
			const host = hostOf({ [pull(14)]: draft() });
			chmodSync(folder, 0o000);
			try {
				const ended = await endOwnDrafts(dir, QUEST, host, NOON);

				expect(host.closed).toEqual([]);
				expect(draftsEndedSaid(ended)).toBe(
					`Couldn't close 1: what it proposed (its record can't be read). ${CLOSE_THE_REST}`,
				);
			} finally {
				chmodSync(folder, 0o700);
			}
		},
	);

	it("names every draft it closed, in the order a reader finds them", async () => {
		const urls = Array.from({ length: 11 }, (_, at) => pull(at + 20));
		keepProposed(dir, QUEST, [...urls].reverse());
		const host = hostOf(Object.fromEntries(urls.map((url) => [url, draft()])));

		const ended = await endOwnDrafts(dir, QUEST, host, NOON);

		expect(draftsEndedSaid(ended)).toBe(
			`Closed 11 drafts it proposed, since nothing takes an abandoned quest's draft up: ${urls.join(", ")}. review_offer reopen with its link opens one again.`,
		);
	});
});

describe("the hosts of a retiring quest's drafts, as the review providers reach them", () => {
	afterEach(() => clearReviewProviders());

	it("closes a draft only the signed-in account spoke on, through its provider", async () => {
		keepProposed(dir, QUEST, [pull(40)]);
		const closed = registerDraftProvider({
			writer: WRITER,
			messages: [WRITER],
		});

		const ended = await endOwnDrafts(dir, QUEST, draftHost(1_000), NOON);

		expect(closed).toEqual([{ url: pull(40), why: DRAFT_CLOSED_WHY }]);
		expect(ended.closed).toEqual([pull(40)]);
	});

	for (const where of ["reviews", "threads", "messages"] as const) {
		it(`leaves a draft another account spoke on in its ${where}`, async () => {
			keepProposed(dir, QUEST, [pull(41)]);
			const closed = registerDraftProvider({
				writer: WRITER,
				[where]: ["heron"],
			});

			const ended = await endOwnDrafts(dir, QUEST, draftHost(1_000), NOON);

			expect(closed).toEqual([]);
			expect(ended.left).toEqual([
				{ url: pull(41), why: "heron reviewed it or commented on it" },
			]);
		});
	}

	it("leaves a change its provider reads as out of draft", async () => {
		keepProposed(dir, QUEST, [pull(42)]);
		const closed = registerDraftProvider({
			writer: WRITER,
			over: { draft: false },
		});

		await endOwnDrafts(dir, QUEST, draftHost(1_000), NOON);

		expect(closed).toEqual([]);
	});

	it("says a link no provider claims, and closes nothing", async () => {
		keepProposed(dir, QUEST, [pull(43)]);

		const ended = await endOwnDrafts(dir, QUEST, draftHost(1_000), NOON);

		expect(ended.failed).toEqual([
			{ url: pull(43), why: "no host here reads it" },
		]);
	});

	it("says a host that gave no answer in time, and closes nothing", async () => {
		keepProposed(dir, QUEST, [pull(44)]);
		const closed = registerDraftProvider({ writer: WRITER, silent: true });

		const ended = await endOwnDrafts(dir, QUEST, draftHost(20), NOON);

		expect(closed).toEqual([]);
		expect(ended.failed).toEqual([
			{ url: pull(44), why: "its host gave no answer in time" },
		]);
	});
});
