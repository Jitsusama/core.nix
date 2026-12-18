/**
 * What the person bid and arranged, read once outside a fence and
 * laid inside it as two files, for the program that posts a review in
 * their name where the fence gives it no socket of the node's.
 *
 * The act `review-post` runs fenced on the person's own machine, and
 * the node's socket is not passed into that fence. With no say read,
 * a show or a decline of theirs would hold no post.
 */

import { describe, expect, it } from "vitest";
import {
	saidForRow,
	saidFrom,
	TOLD_ARRANGEMENTS,
	TOLD_BIDDINGS,
	toldReads,
} from "../../../lib/mesh/biddings-told.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";
import { arranged, bid, CHANGE, OF } from "./support/bidden-records.ts";

/** A node that speaks the daemon interface and lists `held` by kind. */
const lists = (held: Record<string, object[]>) =>
	node((asked) => {
		if (asked.ask === "hello") return ['{"id":1,"domain":"node"}'];
		const records = held[String(asked.kind)];
		return records === undefined
			? ['{"id":2,"error":{"code":"unknown-kind","message":"none such"}}']
			: [JSON.stringify({ id: 2, records })];
	});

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

		const ended = await saidForRow(["bidding"], () => `${dir}/worker.sock`);

		expect(ended).toMatchObject({ out: expect.stringMatching(/\n$/) });
		const said = saidFrom("out" in ended ? ended.out : "");
		expect(said).toMatchObject({ replaceable: false });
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
	const file = (line: string, replaceable = false) =>
		`${JSON.stringify({ line, replaceable })}\n`;

	it("is nothing where the row laid neither, so the sockets are asked as before", () => {
		expect(toldReads({}, () => "")).toBeUndefined();
	});

	it("reads a bidding and an arrangement as the node's own", async () => {
		const { env, read } = laid({
			"/told/b": file(post),
			"/told/a": file(lets),
		});

		const told = toldReads(env, read);

		const reads =
			told !== undefined && "reads" in told ? told.reads : undefined;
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

		const holds = toldReads(held.env, held.read);
		const posts = toldReads(let_.env, let_.read);

		const of = (told: ReturnType<typeof toldReads>) =>
			told !== undefined && "reads" in told ? told.reads : undefined;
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
	])("says why where %s", (_what, { env, read }, why) => {
		expect(toldReads(env, read)).toEqual({ why });
	});
});
