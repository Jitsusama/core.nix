/**
 * The void's door as the agents daemon runs it: an ask on standard
 * input, an answer on standard output, with the node's cells, the mesh
 * folder and the void's record read and written where they stand.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { beforeEach, describe, expect, it } from "vitest";
import { folderTransport } from "../../lib/mesh/transport.ts";
import {
	cellsIn,
	doorAt,
	type Places,
	placesOf,
} from "../../scripts/void-line.ts";
import { scratchFolder } from "../support/firings-scratch.ts";

const SCRIPT = join(
	dirname(fileURLToPath(import.meta.url)),
	"..",
	"..",
	"scripts",
	"void-line.ts",
);

/** A folder for the node's, the mesh's and the void's files, fresh each test. */
const fresh = scratchFolder("void-line-");
let scratch = "";

beforeEach(() => {
	scratch = fresh();
});

describe("the cells the node lists", () => {
	it("are those with a session to read a line, by address, with what each is for", () => {
		const cells = cellsIn(
			JSON.stringify({
				records: [
					{
						key: "cell:K3STRL",
						standing: "moving",
						title: "π - Tides at the gauge",
					},
					{ key: "cell:0SPREY", standing: "dormant", title: "Oars counted" },
					{ key: "cell:SK1FF0", standing: "quiet" },
					{ key: "cell:T3RN00", title: "A quest with no session" },
					{
						key: "cell:G0NE00",
						standing: "unreachable",
						title: "Out of reach",
					},
					{ key: "tie:K3STRL", standing: "moving" },
					"no record",
				],
			}),
		);

		expect([...cells]).toEqual([
			["K3STRL", "Tides at the gauge"],
			["0SPREY", "Oars counted"],
			["SK1FF0", ""],
		]);
	});

	it.each([
		["no answer", undefined],
		["no JSON", "the node is starting"],
		["an error", '{"error":"no such kind"}'],
	])("are none where the node gave %s", (_what, answer) => {
		expect(cellsIn(answer).size).toBe(0);
	});
});

describe("where the program reads and writes", () => {
	it("is what its words name", () => {
		expect(
			placesOf(
				[
					"--record",
					"/var/lib/void",
					"--node",
					"/run/mycelium/home.sock",
					"--quests",
					"/data/quests",
					"--messages",
					"/state/messages",
				],
				{},
			),
		).toEqual({
			record: "/var/lib/void",
			node: "/run/mycelium/home.sock",
			quests: "/data/quests",
			messages: "/state/messages",
		});
	});

	it("keeps the record in void under the state folder when none is named", () => {
		expect(placesOf([], { XDG_STATE_HOME: "/state" }).record).toBe(
			"/state/void",
		);
	});

	it("asks a room's worker socket for its cells where there is one", () => {
		expect(
			placesOf([], { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" })
				.node,
		).toBe("/run/mycelium/worker.sock");
	});
});

function places(): Places {
	return {
		record: join(scratch, "void"),
		messages: join(scratch, "messages"),
		quests: join(scratch, "quests"),
		node: undefined,
	};
}

describe("the door over a mesh folder", () => {
	it("sends a question to the cell's own group, from the void's address", () => {
		const transport = folderTransport(places().messages);
		const door = doorAt(places(), transport, async () => new Map());

		const sent = door.send({
			from: "V01D01",
			to: "K3STRL",
			text: "his line",
			re: "1765893990000-K3STRL-7-aa11bb22",
		});

		expect(transport.read(sent.id)).toMatchObject({
			from: "V01D01",
			to: ["@K3STRL"],
			intent: "question",
			text: "his line",
			re: "1765893990000-K3STRL-7-aa11bb22",
		});
		expect(sent.id.slice(-sent.short.length - 1)).toBe(`-${sent.short}`);
		expect(door.whole(sent.short)).toBe(sent.id);
		expect(door.whole("ffffffff")).toBeUndefined();
	});

	it("asks the node for its cells once, however often they are read", async () => {
		let asks = 0;
		const door = doorAt(
			places(),
			folderTransport(places().messages),
			async () => {
				asks += 1;
				return new Map([["K3STRL", "Tides at the gauge"]]);
			},
		);

		expect(await door.title("K3STRL")).toBe("Tides at the gauge");
		expect(await door.title("0SPREY")).toBeUndefined();
		expect(asks).toBe(1);
	});
});

describe("the program run on a line", () => {
	function run(ask: unknown): {
		answer: Record<string, unknown>;
		status: number | null;
	} {
		const state = join(scratch, "state");
		const quests = join(scratch, "quests");
		mkdirSync(quests, { recursive: true });
		const ran = spawnSync(
			process.execPath,
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				SCRIPT,
				"--record",
				join(state, "void"),
			],
			{
				input: typeof ask === "string" ? ask : JSON.stringify(ask),
				encoding: "utf8",
				env: {
					PATH: process.env.PATH ?? "",
					HOME: scratch,
					XDG_STATE_HOME: state,
					XDG_DATA_HOME: join(scratch, "data"),
					XDG_RUNTIME_DIR: join(scratch, "run"),
					PI_QUESTS_ROOT: quests,
				},
			},
		);
		return {
			answer: JSON.parse(ran.stdout) as Record<string, unknown>,
			status: ran.status,
		};
	}

	it("writes down a line nothing claims and answers that none holds it", () => {
		const at = new Date(2026, 11, 16, 14, 5, 30).getTime();

		const { answer, status } = run({
			does: "say",
			text: "weather has no drawer",
			at,
			hears: "V01D01",
		});

		expect(status).toBe(0);
		expect(answer).toMatchObject({
			void: { went: "unheld", line: "2026-12-16 14:05" },
		});
		expect(
			readFileSync(join(scratch, "state", "void", "2026-12-16.md"), "utf8"),
		).toBe("- 14:05 weather has no drawer → ?\n");
	});

	it("sends a reply to the cell the record says has the line", () => {
		const record = join(scratch, "state", "void");
		mkdirSync(record, { recursive: true });
		writeFileSync(
			join(record, "answers.jsonl"),
			`${JSON.stringify({
				line: "2026-12-16 14:05",
				event: "spawned",
				cell: "0SPREY",
			})}\n`,
		);

		const { answer } = run({
			does: "reply",
			line: "2026-12-16 14:05",
			text: "the red one",
			at: new Date(2026, 11, 16, 14, 9).getTime(),
			hears: "V01D01",
		});

		expect(answer).toMatchObject({
			void: { went: "replied", address: "0SPREY" },
		});
		const messages = join(
			scratch,
			"state",
			"pi",
			"agentic-harness.pi",
			"mesh-workflow",
			"messages",
		);
		const [file = ""] = readdirSync(messages).filter((name) =>
			name.endsWith(".json"),
		);
		expect(
			JSON.parse(readFileSync(join(messages, file), "utf8")),
		).toMatchObject({
			from: "V01D01",
			to: ["@0SPREY"],
			intent: "question",
		});
	});

	it("answers in words what it can't read as an ask, and still exits clean", () => {
		const { answer, status } = run("not json");

		expect(status).toBe(0);
		expect(answer).toMatchObject({ error: { code: "not-an-ask" } });
	});
});
