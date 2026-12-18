/**
 * A review sent to the person's own machine is kept until that
 * machine posts it or refuses it for cause.
 *
 * On 18 December a session on a machine its pull's host refuses asked
 * six times, 20 s apart, was refused each time by a node on an older
 * build, gave up and kept nothing, so two reviews the person had asked
 * for were posted by another session's hand. So the review is written
 * down before anything is asked and asked again for as long as nothing
 * began, and only the judge at that machine ends it without a post.
 */

import { mkdtempSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	type HomePostRefusal,
	HomePostRefused,
	type PostsHome,
} from "../../../../../lib/core/review/posting/home/asked.ts";
import {
	KEPT_LATER_MS,
	KEPT_SOON_MS,
	type KeptPost,
	keptBook,
	keptDigest,
	keptUntilEnded,
} from "../../../../../lib/core/review/posting/home/kept.ts";
import type {
	HomeDraft,
	HomePosted,
} from "../../../../../lib/core/review/posting/home/wire.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";

const DRAFT: HomeDraft = {
	head: HEAD,
	verdict: "comment",
	body: "One thing.",
	remarks: [{ path: "app/shop.rb", line: 12, side: "new", body: "A lock." }],
};

const POSTED: HomePosted = {
	url: `${PAGE}#pullrequestreview-1`,
	author: "robin",
	on: { by: "list" },
	inBody: 0,
};

const KEPT: KeptPost = {
	id: "0123456789abcdef",
	session: "session-one",
	page: PAGE,
	change: "harbour/quay#7",
	draft: DRAFT,
	kept: 1_797_624_000_000,
};

const refused = (kind: HomePostRefusal, said: string = kind) =>
	new HomePostRefused(kind, said);

/** A machine standing in for the person's own: it ends each round in turn. */
function standIn(...rounds: (HomePosted | HomePostRefused)[]) {
	const paused: number[] = [];
	const waited: string[] = [];
	let asked = 0;
	const posts: PostsHome = async () => {
		asked += 1;
		const next = rounds.shift();
		if (next === undefined) throw new Error("asked more than was answered");
		if (next instanceof HomePostRefused) throw next;
		return next;
	};
	const keeping = {
		pause: async (ms: number) => {
			paused.push(ms);
		},
		waits: (why: HomePostRefused) => {
			waited.push(`${why.kind}: ${why.message}`);
		},
	};
	return { posts, keeping, paused, waited, asked: () => asked };
}

describe("the book of reviews kept for the person's own machine", () => {
	it("gives back whole a review it was given, from another reader of the folder", () => {
		const dir = mkdtempSync(join(tmpdir(), "kept-"));

		keptBook(dir).keep(KEPT);

		expect(keptBook(dir).held()).toEqual([KEPT]);
	});

	it("keeps a review from other accounts, as a session's log is kept", () => {
		const dir = mkdtempSync(join(tmpdir(), "kept-"));
		const book = keptBook(dir);

		book.keep(KEPT);

		expect(statSync(book.file(KEPT.id)).mode & 0o777).toBe(0o600);
	});

	it("holds a review no longer once it is dropped", () => {
		const dir = mkdtempSync(join(tmpdir(), "kept-"));
		const book = keptBook(dir);
		book.keep(KEPT);

		book.drop(KEPT.id);

		expect(book.held()).toEqual([]);
	});

	it("sets an ended review aside where a session reads it, and asks it no more", () => {
		const dir = mkdtempSync(join(tmpdir(), "kept-"));
		const book = keptBook(dir);
		book.keep(KEPT);

		const aside = book.aside(KEPT.id);

		expect(book.held()).toEqual([]);
		expect(readdirSync(join(dir, "ended"))).toEqual([`${KEPT.id}.json`]);
		expect(aside).toBe(join(dir, "ended", `${KEPT.id}.json`));
	});

	it.each([
		["no JSON", "{"],
		["another session's id shape", JSON.stringify({ ...KEPT, session: 7 })],
		[
			"a draft the person's own machine would not read",
			JSON.stringify({ ...KEPT, draft: { ...DRAFT, head: "main" } }),
		],
		[
			"a page that is no pull's",
			JSON.stringify({ ...KEPT, page: "https://example.com/x" }),
		],
		["a key it does not know", JSON.stringify({ ...KEPT, as: "root" })],
	])("leaves out a file that holds %s", (_what, text) => {
		const dir = mkdtempSync(join(tmpdir(), "kept-"));
		const book = keptBook(dir);
		book.keep(KEPT);
		writeFileSync(join(dir, "fedcba9876543210.json"), text);

		expect(book.held()).toEqual([KEPT]);
	});

	it("reads an empty book where nothing was ever kept", () => {
		const dir = join(mkdtempSync(join(tmpdir(), "kept-")), "never-made");

		expect(keptBook(dir).held()).toEqual([]);
	});
});

describe("the digest a session's log holds of a review it kept", () => {
	it("is of where the review goes and its words, whichever session keeps it and when", () => {
		const later: KeptPost = { ...KEPT, session: "session-two", kept: 2 };

		expect(keptDigest(later)).toBe(keptDigest(KEPT));
		expect(keptDigest(KEPT)).toMatch(/^[0-9a-f]{64}$/);
	});

	it.each([
		["its summary", { ...KEPT, draft: { ...DRAFT, body: "Another." } }],
		[
			"its verdict",
			{ ...KEPT, draft: { ...DRAFT, verdict: "approve" as const } },
		],
		["a remark", { ...KEPT, draft: { ...DRAFT, remarks: [] } }],
		["the pull it goes on", { ...KEPT, page: `${PAGE}0` }],
	])("is another once %s is another", (_what, other) => {
		expect(keptDigest(other)).not.toBe(keptDigest(KEPT));
	});
});

describe("a kept review", () => {
	it("is asked again for as long as that machine is busy, and ends as it posts", async () => {
		const busy = refused("busy");
		const home = standIn(busy, busy, busy, busy, busy, busy, busy, POSTED);

		const ended = await keptUntilEnded(KEPT, home.posts, home.keeping);

		expect(ended).toEqual({ posted: POSTED });
		expect(home.asked()).toBe(8);
		expect(home.paused).toEqual(new Array(7).fill(KEPT_SOON_MS));
	});

	it("is asked again, further apart, where the node began no post", async () => {
		const node = refused("node", "skiff feeds no run that a worker asks yet");
		const home = standIn(node, node, POSTED);

		const ended = await keptUntilEnded(KEPT, home.posts, home.keeping);

		expect(ended).toEqual({ posted: POSTED });
		expect(home.paused).toEqual([KEPT_LATER_MS, KEPT_LATER_MS]);
	});

	it("says why it waits once, and again only where the words change", async () => {
		const older = refused("node", "skiff feeds no run that a worker asks yet");
		const gone = refused("node", "skiff is out of reach");
		const home = standIn(older, older, gone, gone, POSTED);

		await keptUntilEnded(KEPT, home.posts, home.keeping);

		expect(home.waited).toEqual([
			"node: skiff feeds no run that a worker asks yet",
			"node: skiff is out of reach",
		]);
	});

	it.each<HomePostRefusal>([
		"held",
		"moved",
		"gate",
		"shape",
		"approved",
		"again",
		"strict",
		"no-road",
	])("ends, asked no more, where it is refused as %s", async (kind) => {
		const cause = refused(kind);
		const home = standIn(cause);

		const ended = await keptUntilEnded(KEPT, home.posts, home.keeping);

		expect(ended).toEqual({ refused: cause });
		expect(home.asked()).toBe(1);
		expect(home.paused).toEqual([]);
	});

	it("is asked again where its answer was cut, and stands where that machine then says it posted it", async () => {
		const home = standIn(refused("cut"), refused("again"));

		const ended = await keptUntilEnded(KEPT, home.posts, home.keeping);

		expect(ended).toEqual({ stands: true });
		expect(home.paused).toEqual([KEPT_SOON_MS]);
	});

	it("is asked again where what that machine read of the person's say was too old", async () => {
		const home = standIn(refused("old"), POSTED);

		expect(await keptUntilEnded(KEPT, home.posts, home.keeping)).toEqual({
			posted: POSTED,
		});
		expect(home.paused).toEqual([KEPT_SOON_MS]);
	});

	it("ends where that machine could not post it three times running in the same words", async () => {
		const failed = refused("failed", "the host took no review: 422");
		const home = standIn(failed, failed, failed);

		const ended = await keptUntilEnded(KEPT, home.posts, home.keeping);

		expect(ended).toEqual({ refused: failed });
		expect(home.paused).toEqual([KEPT_LATER_MS, KEPT_LATER_MS]);
	});

	it("counts a failure anew once that machine fails in other words or for another cause", async () => {
		const first = refused("failed", "the host could not be read: 502");
		const other = refused("failed", "the host could not be read: 503");
		const home = standIn(first, first, refused("busy"), other, other, POSTED);

		expect(await keptUntilEnded(KEPT, home.posts, home.keeping)).toEqual({
			posted: POSTED,
		});
	});

	it("waits out the round its publish already asked before it asks again", async () => {
		const home = standIn(POSTED);

		await keptUntilEnded(KEPT, home.posts, home.keeping, {
			first: refused("node", "skiff is out of reach"),
		});

		expect(home.paused).toEqual([KEPT_LATER_MS]);
		expect(home.waited).toEqual(["node: skiff is out of reach"]);
	});

	it("stops asking as its signal fires, with nothing ended", async () => {
		const stop = new AbortController();
		let asked = 0;
		const posts: PostsHome = async () => {
			asked += 1;
			throw refused("busy");
		};
		const pause = async (_ms: number, signal?: AbortSignal) => {
			stop.abort();
			signal?.throwIfAborted();
		};

		await expect(
			keptUntilEnded(KEPT, posts, { pause }, { signal: stop.signal }),
		).rejects.toThrow();
		expect(asked).toBe(1);
	});

	it("lets through an error that is no refusal of that machine's", async () => {
		const posts: PostsHome = async () => {
			throw new Error("this machine's node is gone");
		};

		await expect(
			keptUntilEnded(KEPT, posts, { pause: async () => undefined }),
		).rejects.toThrow("this machine's node is gone");
	});
});
