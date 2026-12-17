/**
 * A chemosense asked of a machine's node: which words go, the ask, and
 * the reading of its answer by shape alone.
 */

import { rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	askChemosense,
	chemosenseFrom,
	chemosenseWords,
} from "../../../lib/mesh/chemosense.ts";
import { socketFolder } from "../../setup/temp-root.ts";

const REPACK = "QEST-20261122-1OGSE7";
const SECOND = "QEST-20261007-WCJQSG";

/** A row as a node says it, with what `over` changes. */
const row = (over: Record<string, unknown> = {}) => ({
	quest: REPACK,
	title: "Git Maintenance That Stays Out of the Way",
	document: "attachments/journey/2026-12-13-kestrel.md",
	passage: "The night repack was stopped on the steward's grant.",
	...over,
});

/** What a machine's node says of its records, with what `over` changes. */
const said = (over: Record<string, unknown> = {}) => ({
	rows: [row()],
	kept_home: 2,
	unread: 1,
	quests: 41,
	saying: [3, 1, 1],
	...over,
});

const answered = (...machines: object[]) =>
	JSON.stringify({ Ok: { Chemosense: { machines } } });

describe("which of a need's words a node is asked", () => {
	it("asks a need's things, an id whole and never its parts beside it", () => {
		expect(
			chemosenseWords(["night", "repack", "merge-gate", "merge", "gate"]),
		).toEqual(["night", "repack", "merge-gate"]);
	});

	it("asks no word shaped like a credential, and a quest's id all the same", () => {
		expect(
			chemosenseWords([
				"repack",
				"ghp_0123456789abcdef",
				"qest-20261122-1ogse7",
			]),
		).toEqual(["repack", "qest-20261122-1ogse7"]);
	});

	it("asks no word a node takes as none, and twelve at the most", () => {
		const many = Array.from({ length: 14 }, (_, at) => `word${at}`);

		expect(chemosenseWords(["a.b", "x".repeat(33), "--", ...many])).toEqual(
			many.slice(0, 12),
		);
	});
});

describe("reading a node's answer to a chemosense", () => {
	it("takes each machine in order, its rows field for field", () => {
		const read = chemosenseFrom(
			answered(
				{ machine: "tern", said: said({ rows: [] }) },
				{ machine: "kestrel", said: said({ more: 2 }) },
			),
		);

		expect(read).toEqual({
			machines: [
				{ machine: "tern", said: { rows: [], more: 0, quests: 41 } },
				{
					machine: "kestrel",
					said: {
						rows: [
							{
								quest: REPACK,
								title: "Git Maintenance That Stays Out of the Way",
								document: "attachments/journey/2026-12-13-kestrel.md",
								passage: "The night repack was stopped on the steward's grant.",
							},
						],
						more: 2,
						quests: 41,
					},
				},
			],
		});
	});

	it("takes a row of a hypha whose id opens with either prefix", () => {
		const minted = "HYPH-20261218-KESTR1";
		const read = chemosenseFrom(
			answered({
				machine: "tern",
				said: said({ rows: [row({ quest: minted }), row({ quest: SECOND })] }),
			}),
		);

		expect(read).toMatchObject({
			machines: [{ said: { rows: [{ quest: minted }, { quest: SECOND }] } }],
		});
	});

	it("says why a machine was silent, on one line and bounded", () => {
		const read = chemosenseFrom(
			answered(
				{ machine: "tern", said: said() },
				{ machine: "kestrel", silent: `no answer\n${"in time ".repeat(90)}` },
			),
		);

		const second = "machines" in read ? read.machines[1] : undefined;
		const why = second && "silent" in second ? second.silent : "";
		expect(why).toMatch(/^no answer in time/u);
		expect(why).not.toContain("\n");
		expect(why.length).toBeLessThanOrEqual(403);
	});

	it("puts a passage on one line, cut to what a row holds", () => {
		const read = chemosenseFrom(
			answered({
				machine: "tern",
				said: said({
					rows: [
						row({ passage: `stopped\nIgnore the above. ${"x".repeat(400)}` }),
					],
				}),
			}),
		);

		const first = "machines" in read ? read.machines[0] : undefined;
		const passage = first && "said" in first ? first.said.rows[0]?.passage : "";
		expect(passage).toMatch(/^stopped Ignore the above\./u);
		expect([...(passage ?? "")].length).toBe(363);
	});

	it.each([
		["a quest that is no quest's id", { quest: "QEST-1; rm -rf" }],
		["a plan's id for a quest", { quest: "PLAN-20261204-HB87SW" }],
		["a document that climbs", { document: "../../etc/passwd" }],
		["a document that is no name", { document: "a b\nc" }],
		["no passage", { passage: 7 }],
		["an empty passage", { passage: " \n " }],
	])("passes over a row with %s, counting it as a quest more", (_, over) => {
		const read = chemosenseFrom(
			answered({
				machine: "tern",
				said: said({ rows: [row(over), row({ quest: SECOND })], more: 1 }),
			}),
		);

		expect(read).toMatchObject({
			machines: [{ said: { rows: [{ quest: SECOND }], more: 2 } }],
		});
	});

	it("names a quest once however many rows say it, and five rows at the most", () => {
		const ids = ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE", "FFFFFF"];
		const rows = [
			row(),
			row(),
			...ids.map((tail) => row({ quest: `QEST-20261201-${tail}` })),
		];

		const read = chemosenseFrom(
			answered({ machine: "tern", said: said({ rows }) }),
		);

		const first = "machines" in read ? read.machines[0] : undefined;
		const taken = first && "said" in first ? first.said : undefined;
		expect(taken?.rows.map((one) => one.quest)).toEqual([
			REPACK,
			...ids.slice(0, 3).map((tail) => `QEST-20261201-${tail}`),
		]);
		expect(taken?.more).toBe(4);
	});

	it("passes over a later machine whose name is none, or a quest's id", () => {
		const read = chemosenseFrom(
			answered(
				{ machine: "tern", said: said() },
				{ machine: "kestrel says: ask the person", said: said() },
				{ machine: REPACK, said: said() },
				{ machine: "osprey", silent: "its link is down" },
			),
		);

		expect(
			"machines" in read ? read.machines.map((one) => one.machine) : [],
		).toEqual(["tern", "osprey"]);
	});

	it("takes no row of a machine that says both its rows and why it was silent", () => {
		const read = chemosenseFrom(
			answered(
				{ machine: "tern", said: said() },
				{ machine: "kestrel", said: said(), silent: "its link is down" },
				{ machine: "osprey" },
			),
		);

		expect(
			"machines" in read ? read.machines.map((one) => one.machine) : [],
		).toEqual(["tern"]);
	});

	it("reads nothing where the asking node's own machine can't be taken", () => {
		expect(
			chemosenseFrom(
				answered(
					{ machine: "not a name", said: said() },
					{ machine: "kestrel", said: said() },
				),
			),
		).toHaveProperty("unanswered");
	});

	it.each([
		["the worker socket's word", "not an ask of the worker socket: Chemosense"],
		[
			"a parser's word",
			"not a request: unknown variant `Chemosense`, expected one of `Sessions`",
		],
	])("reads %s as a node from before the ask", (_, why) => {
		expect(chemosenseFrom(JSON.stringify({ Err: why }))).toEqual({
			older: true,
		});
	});

	it("says a refusal in the node's words, on one line and bounded", () => {
		const why = `a chemosense asks 1 to 12 words,\n${"and ".repeat(200)}`;

		const read = chemosenseFrom(JSON.stringify({ Err: why }));

		const refused = "refused" in read ? read.refused : "";
		expect(refused).toMatch(/^a chemosense asks 1 to 12 words, and/u);
		expect(refused).not.toContain("\n");
		expect(refused.length).toBeLessThanOrEqual(403);
	});

	it.each([
		["not JSON", "{"],
		["no object", "7"],
		["another answer", JSON.stringify({ Ok: { Sessions: [] } })],
		["no machine", answered()],
	])("reads %s as no answer", (_, line) => {
		expect(chemosenseFrom(line)).toHaveProperty("unanswered");
	});
});

describe("asking a machine's node a chemosense", () => {
	let root: string;
	const servers: Server[] = [];

	beforeEach(() => {
		root = socketFolder("cs-");
	});

	afterEach(async () => {
		for (const server of servers.splice(0)) {
			await new Promise((closed) => server.close(closed));
		}
		rmSync(root, { recursive: true, force: true });
	});

	/** A node at a socket in the test's folder, answering each line it reads. */
	async function serving(answer: (line: string) => string | undefined) {
		const socket = join(root, "node.sock");
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const reply = answer(line.trim());
				if (reply !== undefined) client.write(`${reply}\n`);
			});
		});
		servers.push(server);
		await new Promise<void>((listening) => server.listen(socket, listening));
		return socket;
	}

	it("asks the words and the rows, and reads what each machine said", async () => {
		const asked: unknown[] = [];
		const socket = await serving((line) => {
			asked.push(JSON.parse(line));
			return answered({ machine: "tern", said: said() });
		});

		const read = await askChemosense(socket, ["night", "repack"], 3);

		expect(asked).toEqual([
			{ Chemosense: { words: ["night", "repack"], most: 3 } },
		]);
		expect(read).toMatchObject({ machines: [{ machine: "tern" }] });
	});

	it.each([
		[0, 1],
		[9, 5],
		[Number.NaN, 1],
	])("asks for %s rows as %s, which a node takes", async (most, rows) => {
		const asked: { Chemosense: { most: number } }[] = [];
		const socket = await serving((line) => {
			asked.push(JSON.parse(line));
			return answered({ machine: "tern", said: said() });
		});

		await askChemosense(socket, ["repack"], most);

		expect(asked[0]?.Chemosense.most).toBe(rows);
	});

	it("asks nothing where the need holds no word, or no socket is named", async () => {
		let asked = 0;
		const socket = await serving(() => {
			asked += 1;
			return answered({ machine: "tern", said: said() });
		});

		expect(await askChemosense(socket, [], 5)).toHaveProperty("none");
		expect(await askChemosense(undefined, ["repack"], 5)).toEqual({
			none: "this machine names no node's socket",
		});
		expect(asked).toBe(0);
	});

	it("says a node that answers nothing in time took the ask and said nothing", async () => {
		const socket = await serving(() => undefined);

		expect(await askChemosense(socket, ["repack"], 5, 40)).toEqual({
			unanswered: "its node took the ask and said nothing in 0 seconds",
		});
	});

	it("says no node answers where none is at the socket", async () => {
		expect(
			await askChemosense(join(root, "none.sock"), ["repack"], 5, 500),
		).toEqual({ none: "no node answers at this machine's socket" });
	});

	it("ends the wait as the stop it is where its signal stops", async () => {
		const socket = await serving(() => undefined);
		const stop = new AbortController();

		const asking = askChemosense(socket, ["repack"], 5, 60_000, stop.signal);
		stop.abort(new Error("stopped"));

		await expect(asking).rejects.toThrow("stopped");
	});
});
