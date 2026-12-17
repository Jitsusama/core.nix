/**
 * mesh_recall on a machine whose node answers a chemosense: a record
 * only another machine keeps is named with its machine and its passage,
 * and the day's line says which machine keeps it and how long the node
 * took.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { createServer, type Server, type Socket } from "node:net";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { JOURNEY_POINTER } from "../../../lib/internal/quest/documents/journey.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { socketFolder } from "../../setup/temp-root.ts";
import { fixture, startSession } from "./support/mesh.ts";

const REPACK = "QEST-20261206-5HJZ8Z";
const FAR = "QEST-20261122-1OGSE7";

/** The fixture's session's own quest. */
const OWN = "QEST-20261021-7M6JKG";

let servers: Server[] = [];
let clients: Socket[] = [];
/** The runtime folders a case's nodes serve in, removed after it. */
let runtimes: string[] = [];

afterEach(async () => {
	for (const client of clients) client.destroy();
	clients = [];
	await Promise.all(
		servers.map((server) => new Promise((done) => server.close(done))),
	);
	servers = [];
	for (const runtime of runtimes)
		rmSync(runtime, { recursive: true, force: true });
	runtimes = [];
});

/** What a machine's node says of its own records. */
const said = (rows: object[], over: Record<string, unknown> = {}) => ({
	rows,
	kept_home: 0,
	unread: 0,
	quests: 41,
	saying: [],
	...over,
});

/** The row a machine's node names the far quest by. */
const farRow = (over: Record<string, unknown> = {}) => ({
	quest: FAR,
	title: "Keep Every Cell Moving",
	document: "attachments/journey/2026-12-13-kestrel.md",
	passage: "The night repack was stopped: it held the lock a slice needs.",
	...over,
});

/**
 * A node at the socket the realm `work` is found by, answering a
 * chemosense with `line` and knowing no other ask, and the environment
 * a session reaches it by. `asked` takes each chemosense it was asked.
 */
async function sensing(
	line: string,
	asked: unknown[] = [],
): Promise<NodeJS.ProcessEnv> {
	// Apart from the fixture's root, whose depth a socket's path can't take.
	const runtime = socketFolder("mrf-");
	runtimes.push(runtime);
	mkdirSync(join(runtime, "mycelium"), { recursive: true });
	const server = createServer((client) => {
		client.setEncoding("utf8");
		clients.push(client);
		client.on("error", () => client.destroy());
		let heard = "";
		client.on("data", (chunk: string) => {
			heard += chunk;
			for (let end = heard.indexOf("\n"); end >= 0; end = heard.indexOf("\n")) {
				const ask: unknown = JSON.parse(heard.slice(0, end));
				heard = heard.slice(end + 1);
				if (!client.writable) continue;
				// An ask is a word alone, as `"Flows"`, or a key and what it asks.
				const keyed = isRecord(ask) ? ask : {};
				if ("Chemosense" in keyed) {
					asked.push(ask);
					client.write(`${line}\n`);
				} else {
					client.write(
						`${JSON.stringify({ id: keyed.id, error: { code: "unknown-kind" } })}\n`,
					);
				}
			}
		});
	});
	servers.push(server);
	await new Promise<void>((listening) =>
		server.listen(join(runtime, "mycelium", "work.sock"), listening),
	);
	return { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: runtime };
}

/** A node's answer naming these machines, the asking node's own first. */
const machines = (...each: object[]) =>
	JSON.stringify({ Ok: { Chemosense: { machines: each } } });

/** The repack's quest among this machine's own, its journey saying why. */
function repackQuest(): void {
	const file = join(fixture.paths.quests, REPACK, "README.md");
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(
		file,
		[
			`---\nid: ${REPACK}\nstatus: active\n---\n`,
			"# Git Maintenance That Stays Out of the Way\n",
			"## 🌄 Journey\n",
			`${JOURNEY_POINTER}\n`,
			"- **2026-12-13 06:41 +00:00**: The night repack was stopped on the steward's grant.",
			"",
		].join("\n"),
	);
}

type Tools = Awaited<ReturnType<typeof startSession>>["tools"];

/** Asks the tool what the records hold about `about`. */
async function recalling(tools: Tools, about: string): Promise<string> {
	const answer = await tools.get("mesh_recall")?.execute("call-1", { about });
	return answer?.content[0]?.text ?? "";
}

/** The one line kept of the recalls here, whatever day it fell in. */
function keptRecall(): Record<string, unknown> {
	const folder = join(fixture.paths.mesh, "recalls");
	const [day] = readdirSync(folder);
	return JSON.parse(readFileSync(join(folder, day ?? ""), "utf8"));
}

describe("mesh_recall where this machine's node answers for another machine", () => {
	it("names a record only the other machine keeps after those read here, with its machine and passage", async () => {
		repackQuest();
		const asked: unknown[] = [];
		const env = await sensing(
			machines(
				{ machine: "tern", said: said([]) },
				{ machine: "kestrel", said: said([farRow()], { more: 2 }) },
			),
			asked,
		);
		const { tools } = await startSession(env);

		const told = await recalling(tools, "why was the night repack stopped");

		expect(asked).toEqual([
			{ Chemosense: { words: ["night", "repack", "stopped"], most: 5 } },
		]);
		expect(told).toContain(
			"2 records are named that hold night repack stopped",
		);
		expect(told).toMatch(
			/Its node asked 1 other machine in \d+ ms: kestrel's node read 41 hyphae there and names 1, and 2 more there say it\./u,
		);
		expect(told).toContain(`1. ${REPACK} «Git Maintenance`);
		expect(told).toContain(
			`2. ${FAR} «Keep Every Cell Moving» is kept on kestrel, whose node names it. No live cell is on it: the record answers in its place.\n   - attachments/journey/2026-12-13-kestrel.md: «The night repack was stopped: it held the lock a slice needs.»`,
		);
	});

	it("keeps which machine keeps a record and how long its node took, with no passage", async () => {
		repackQuest();
		const env = await sensing(
			machines(
				{ machine: "tern", said: said([]) },
				{ machine: "kestrel", said: said([farRow()]) },
				{ machine: "osprey", silent: "no answer inside the wait" },
			),
		);
		const { tools } = await startSession(env);

		await recalling(tools, "night repack stopped");

		const kept = keptRecall();
		expect(kept).toMatchObject({
			found: [
				{ hypha: REPACK, cells: [] },
				{ hypha: FAR, cells: [], machine: "kestrel" },
			],
			node: { asked: 2, silent: 1 },
			by: "recall",
		});
		expect(kept.node).toHaveProperty("ms");
		expect(JSON.stringify(kept)).not.toContain("lock");
	});

	it("names the other machine's record where none here holds the words", async () => {
		const env = await sensing(
			machines(
				{ machine: "tern", said: said([]) },
				{ machine: "kestrel", said: said([farRow()]) },
			),
		);
		const { tools } = await startSession(env);

		const told = await recalling(tools, "night repack stopped");

		expect(told).toContain("One record is named that holds night repack");
		expect(told).toContain(`1. ${FAR} «Keep Every Cell Moving» is kept on`);
	});

	it("passes by its own machine's rows and a quest read here, which the session's read answers", async () => {
		repackQuest();
		const env = await sensing(
			machines(
				{ machine: "tern", said: said([farRow()]) },
				{ machine: "kestrel", said: said([farRow({ quest: REPACK })]) },
			),
		);
		const { tools } = await startSession(env);

		const told = await recalling(tools, "night repack stopped");

		expect(told).toContain("One record is named that holds night repack");
		expect(told).not.toContain(FAR);
		expect(told).not.toContain("is kept on");
		expect(keptRecall().found).toEqual([{ hypha: REPACK, cells: [] }]);
	});

	it("names no record of the asker's own quest that another machine keeps", async () => {
		const env = await sensing(
			machines(
				{ machine: "tern", said: said([]) },
				{
					machine: "kestrel",
					said: said([farRow({ quest: OWN }), farRow()]),
				},
			),
		);
		const { tools } = await startSession(env);

		const told = await recalling(tools, "night repack stopped");

		expect(told).toContain("One record is named that holds night repack");
		expect(told).toContain(`1. ${FAR} «Keep Every Cell Moving» is kept on`);
		expect(told).not.toContain(OWN);
		expect(keptRecall().found).toEqual([
			{ hypha: FAR, cells: [], machine: "kestrel" },
		]);
	});

	it("says a machine that was silent, in its node's words as a quote", async () => {
		const env = await sensing(
			machines(
				{ machine: "tern", said: said([]) },
				{ machine: "kestrel", silent: "its link here is «down»\nask again" },
			),
		);
		const { tools } = await startSession(env);

		const told = await recalling(tools, "night repack stopped");

		expect(told).toContain("No record holds night repack stopped");
		expect(told).toMatch(
			/Its node asked 1 other machine in \d+ ms: kestrel's node said nothing \(«its link here is .down. ask again»\)\./u,
		);
		expect(told).not.toContain("A quest kept on another machine is not read");
	});

	it("says a node that asks no other machine read none", async () => {
		const env = await sensing(machines({ machine: "tern", said: said([]) }));
		const { tools } = await startSession(env);

		const told = await recalling(tools, "night repack stopped");

		expect(told).toContain(
			"No other machine's records were read: its node asks none.",
		);
		expect(keptRecall().node).toMatchObject({ asked: 0, silent: 0 });
	});

	it("says a node from before the ask read no other machine, and keeps that it was", async () => {
		repackQuest();
		const env = await sensing(
			JSON.stringify({
				Err: "not a request: unknown variant `Chemosense`, expected one of `Sessions`",
			}),
		);
		const { tools } = await startSession(env);

		const told = await recalling(tools, "night repack stopped");

		expect(told).toContain("One record is named that holds night repack");
		expect(told).toContain(
			"No other machine's records were read: this machine's node is from before it could be asked.",
		);
		expect(keptRecall().node).toMatchObject({ asked: 0, none: "older" });
	});

	it("asks its node no word shaped like a credential", async () => {
		const asked: { Chemosense: { words: string[] } }[] = [];
		const env = await sensing(
			machines({ machine: "tern", said: said([]) }),
			asked,
		);
		const { tools } = await startSession(env);

		await recalling(tools, "night repack ghp_0123456789abcdef stopped");

		expect(asked[0]?.Chemosense.words).toEqual(["night", "repack", "stopped"]);
	});
});
