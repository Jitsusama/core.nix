/**
 * What the person bid and arranged, read once outside a fence and
 * laid inside it as two files, for the program that posts a review in
 * their name where the fence gives it no socket of the node's.
 *
 * The act `review-post` runs fenced on the person's own machine, and
 * the node's socket is not passed into that fence. With no say read,
 * a show or a decline of theirs would hold no post.
 *
 * The files are laid before the program reads the host, so a decline
 * made since would be missed: each line says when its reader read
 * the node, the program reads the files again as its post would
 * leave, and a read more than ten seconds from that instant is too
 * old to post by.
 */

import { describe, expect, it } from "vitest";
import {
	saidForRow,
	saidFrom,
	TOLD_ARRANGEMENTS,
	TOLD_BIDDINGS,
	TOLD_FRESH_MS,
	toldReads,
} from "../../../lib/mesh/biddings-told.ts";
import { dir, useStandInNode } from "../../support/worker-node.ts";
import { arranged, bid, CHANGE, lists, OF } from "./support/bidden-records.ts";

/** The instant the program reads the files at. */
const NOW = Date.parse("2026-12-18T04:00:00Z");

/** The files a row's two commands laid, by the path each variable names. */
const laid = (files: Record<string, string>) => ({
	env: { [TOLD_BIDDINGS]: "/told/b", [TOLD_ARRANGEMENTS]: "/told/a" },
	read: (path: string) => {
		const text = files[path];
		if (text === undefined) throw new Error(`ENOENT: ${path}`);
		return text;
	},
});

describe("the reader a fenced act's row runs before the fence", () => {
	useStandInNode();

	it("prints what the node lists of a kind, and whether a command of this account could listen there", async () => {
		await lists({ bidding: [bid({ mode: "show" })] });

		const ended = await saidForRow(
			["bidding"],
			() => `${dir}/worker.sock`,
			() => NOW,
		);

		expect(ended).toMatchObject({ out: expect.stringMatching(/\n$/) });
		const said = saidFrom("out" in ended ? ended.out : "");
		expect(said).toMatchObject({ replaceable: false, at: NOW });
		expect(JSON.parse(said?.line ?? "{}").records).toHaveLength(1);
	});

	it("ends 1 where no node lists the kind, so no post is made on a guess", async () => {
		await lists({});

		expect(
			await saidForRow(["arrangement"], () => `${dir}/worker.sock`),
		).toEqual({
			code: 1,
			why: `no node at ${dir}/worker.sock listed what the person said (arrangement)`,
		});
	});

	it("takes the realm as a word of the row, and refuses any other words", async () => {
		await lists({ arrangement: [arranged()] });
		const asked: (string | undefined)[] = [];
		const socket = (realm?: string) => {
			asked.push(realm);
			return `${dir}/worker.sock`;
		};

		expect(
			await saidForRow(["arrangement", "--realm", "work"], socket),
		).toHaveProperty("out");
		expect(asked).toEqual(["work"]);
		for (const words of [
			[],
			["hub"],
			["bidding", "--realm"],
			["bidding", "x"],
		]) {
			expect(await saidForRow(words, socket)).toEqual({
				code: 3,
				why: "its words are bidding or arrangement, then --realm NAME where the machine holds more than one",
			});
		}
	});
});

describe("the person's say as a fenced program reads it from the files laid", () => {
	const post = JSON.stringify({ id: 2, records: [bid()] });
	const show = JSON.stringify({ id: 2, records: [bid({ mode: "show" })] });
	const lets = JSON.stringify({ id: 2, records: [arranged()] });
	const decline = JSON.stringify({
		id: 2,
		records: [bid({ mode: "decline" })],
	});
	const file = (line: string, replaceable = false, at = NOW) =>
		`${JSON.stringify({ line, replaceable, at })}\n`;
	/** What the files say, read at `now`. */
	const readAt = ({ env, read }: ReturnType<typeof laid>, now: number = NOW) =>
		toldReads(env, read, () => now)?.();
	const of = (told: ReturnType<typeof readAt>) =>
		told !== undefined && "reads" in told ? told.reads : undefined;

	it("is nothing where the row laid neither, so the sockets are asked as before", () => {
		expect(toldReads({}, () => "")).toBeUndefined();
	});

	it("reads a bidding and an arrangement as the node's own", async () => {
		const reads = of(
			readAt(laid({ "/told/b": file(post), "/told/a": file(lets) })),
		);

		expect(await reads?.bidding(CHANGE)).toMatchObject({
			heard: true,
			bidding: { mode: "post" },
		});
		expect((await reads?.arrangement(OF))?.mode).toBe("post");
	});

	it("reads a hold, and never a post, from a socket a command of this account could listen at", async () => {
		const held = laid({
			"/told/b": file(show, true),
			"/told/a": file(lets, true),
		});
		const let_ = laid({
			"/told/b": file(post, true),
			"/told/a": file(lets, true),
		});

		const holds = readAt(held);
		const posts = readAt(let_);

		expect(await of(holds)?.bidding(CHANGE)).toMatchObject({
			bidding: { mode: "show" },
		});
		expect(await of(posts)?.bidding(CHANGE)).toEqual({
			heard: true,
			replaceable: true,
		});
		expect(await of(posts)?.arrangement(OF)).toBeUndefined();
	});

	it.each([
		[
			"only one of the two is named",
			{ env: { [TOLD_BIDDINGS]: "/told/b" }, read: () => file(post) },
			`${TOLD_BIDDINGS} and ${TOLD_ARRANGEMENTS} are laid together or not at all, and only one is named`,
		],
		[
			"a file is not there",
			laid({ "/told/b": file(post) }),
			`${TOLD_ARRANGEMENTS} names /told/a, which did not read: ENOENT: /told/a`,
		],
		[
			"a file holds no such line",
			laid({ "/told/b": "{}\n", "/told/a": file(lets) }),
			`${TOLD_BIDDINGS} names /told/b, which holds no line its reader wrote`,
		],
		[
			"a line says no instant its reader read the node at",
			laid({
				"/told/b": file(post),
				"/told/a": `${JSON.stringify({ line: lets, replaceable: false })}\n`,
			}),
			`${TOLD_ARRANGEMENTS} names /told/a, which holds no line its reader wrote`,
		],
		[
			"a file is in no shape and the other was read too long before",
			laid({ "/told/b": file(post, false, NOW - 60_000), "/told/a": "{}\n" }),
			`${TOLD_ARRANGEMENTS} names /told/a, which holds no line its reader wrote`,
		],
	])("says why where %s", (_what, { env, read }, why) => {
		expect(toldReads(env, read, () => NOW)?.()).toEqual({ why });
	});

	it("reads the files again each time it is asked, so a decline laid between two reads is heard", async () => {
		const files = { "/told/b": file(post), "/told/a": file(lets) };
		const { env, read } = laid(files);
		const told = toldReads(env, read, () => NOW);

		const before = of(told?.());
		files["/told/b"] = file(decline);
		const after = of(told?.());

		expect(await before?.bidding(CHANGE)).toMatchObject({
			bidding: { mode: "post" },
		});
		expect(await after?.bidding(CHANGE)).toMatchObject({
			bidding: { mode: "decline" },
		});
	});

	it("reads what was read ten seconds before, and nothing read a millisecond earlier", () => {
		const files = laid({ "/told/b": file(post), "/told/a": file(lets) });

		expect(TOLD_FRESH_MS).toBe(10_000);
		expect(readAt(files, NOW + TOLD_FRESH_MS)).toHaveProperty("reads");
		expect(readAt(files, NOW + TOLD_FRESH_MS + 1)).toEqual({
			old: expect.stringContaining("its reader read 11 s before"),
		});
	});

	it.each([
		[
			"the biddings were read too long before",
			{ "/told/b": file(post, false, NOW - 14_400), "/told/a": file(lets) },
			`${TOLD_BIDDINGS} holds what its reader read 15 s before this machine's clock now, and no post goes by a read more than 10 s from it, since the person may have declined since; ask the act again, and its row's readers read anew`,
		],
		[
			"the arrangements were read by a clock ahead of this one",
			{ "/told/b": file(post), "/told/a": file(lets, false, NOW + 60_000) },
			`${TOLD_ARRANGEMENTS} holds what its reader read 60 s ahead of this machine's clock now, and no post goes by a read more than 10 s from it, since the person may have declined since; ask the act again, and its row's readers read anew`,
		],
	])("says the read is too old to post by where %s", (_what, files, old) => {
		expect(readAt(laid(files))).toEqual({ old });
	});
});
