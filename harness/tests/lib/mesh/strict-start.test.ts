/**
 * What a node says of a strict start on a machine: whether the machine
 * starts an agent's session in its strict fence, as it declares, and
 * the end of a hold that began in another.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { socketName } from "../../../lib/internal/socket-name.ts";
import {
	endHeldAt,
	holdEndedFrom,
	strictDeclaredAt,
	strictDeclaredFrom,
} from "../../../lib/mesh/strict-start.ts";

let root: string;
let servers: Server[];

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "strict-start-"));
	servers = [];
});

afterEach(async () => {
	await Promise.all(
		servers.map((server) => new Promise((done) => server.close(done))),
	);
	rmSync(root, { recursive: true, force: true });
});

/** A node at a socket in the test's folder, answering each line it reads. */
async function serving(answer: (line: string) => string | undefined) {
	const socket = join(root, "work.sock");
	const server = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", (line: string) => {
			const said = answer(line.trim());
			if (said !== undefined) client.write(`${said}\n`);
		});
	});
	servers.push(server);
	await new Promise<void>((listening) =>
		server.listen(socketName(socket), listening),
	);
	return socket;
}

/** A launcher as a machine declares one: a program and its words. */
const RUNS = ["/store/run-as-worker-strict", "--"];

/** A `Machines` answer naming skiff, its strict fence declared as `strict`. */
function machines(strict: unknown, name = "skiff"): string {
	return JSON.stringify({
		Ok: {
			Machines: [
				{ name: "tern", declared: { fence: {} } },
				{
					name,
					declared: {
						fence: { fence: { runs: ["/store/run-as-worker-fence"] }, strict },
					},
				},
			],
		},
	});
}

describe("what a machine declares of its strict fence", () => {
	it("starts a session strict where it declares a launcher and holds an agent", () => {
		expect(strictDeclaredFrom(machines({ runs: RUNS }), "skiff")).toEqual({
			kind: "starts",
		});
	});

	it.each([false, null])(
		"starts one where it says it holds no agent as %s",
		(shut) => {
			expect(
				strictDeclaredFrom(
					machines({ runs: RUNS, holds_no_agent: shut }),
					"skiff",
				),
			).toEqual({ kind: "starts" });
		},
	);

	// A word a later build wrote in another shape keeps an agent out no
	// less: read looser, a session would start where the machine says none.
	it.each<unknown>([true, "true", 1, {}])(
		"starts none where it says it holds no agent as %j",
		(shut) => {
			expect(
				strictDeclaredFrom(
					machines({ runs: RUNS, holds_no_agent: shut }),
					"skiff",
				),
			).toEqual({
				kind: "starts none",
				why: "it declares that no agent's session starts in its strict fence",
			});
		},
	);

	it.each<[string, unknown]>([
		["no strict fence", undefined],
		["a strict fence with no launcher", { builders: [] }],
		["a launcher of no words", { runs: [] }],
		["a launcher that is no list of words", { runs: "pi-fence" }],
	])("starts none where it declares %s", (_how, strict) => {
		expect(strictDeclaredFrom(machines(strict), "skiff")).toEqual({
			kind: "starts none",
			why: "it declares no launcher for its strict fence",
		});
	});

	it.each<[string, string, string]>([
		[
			"the answer names no such machine",
			machines({ runs: RUNS }, "kestrel"),
			"the node asked what it declares names no such machine",
		],
		[
			"the machine's fences aren't said",
			JSON.stringify({ Ok: { Machines: [{ name: "skiff" }] } }),
			"its node says no fences that it declares",
		],
		[
			"the answer is a refusal",
			'{"Err":"no"}',
			"the node asked what it declares answered no list of machines",
		],
		[
			"the answer can't be read",
			"junk",
			"the node asked what it declares answered no list of machines",
		],
	])("is unknown where %s", (_how, line, why) => {
		expect(strictDeclaredFrom(line, "skiff")).toEqual({ kind: "unknown", why });
	});

	it("is asked of the node as its machines", async () => {
		const asked: unknown[] = [];
		const socket = await serving((line) => {
			asked.push(JSON.parse(line));
			return machines({ runs: RUNS });
		});
		expect(await strictDeclaredAt(socket, "skiff")).toEqual({ kind: "starts" });
		expect(asked).toEqual(["Machines"]);
	});

	it("is unknown where no node answers", async () => {
		expect(await strictDeclaredAt(join(root, "none.sock"), "skiff")).toEqual({
			kind: "unknown",
			why: "no mycelium node answered what it declares",
		});
		expect(await strictDeclaredAt(undefined, "skiff")).toMatchObject({
			kind: "unknown",
		});
	});
});

describe("ending a hold that began in another fence", () => {
	it("asks the node to end it by its id, and hears that it ended", async () => {
		const asked: unknown[] = [];
		const socket = await serving((line) => {
			asked.push(JSON.parse(line));
			return JSON.stringify({
				Ok: { Ended: { machine: "skiff", held: "h1", ending: "killed" } },
			});
		});
		expect(await endHeldAt(socket, "h1")).toEqual({ ok: true });
		expect(asked).toEqual([{ End: { held: "h1" } }]);
	});

	it("says the node's reason where it refuses", () => {
		expect(holdEndedFrom('{"Err":"h1 is no hold of yours"}')).toEqual({
			ok: false,
			reason: "h1 is no hold of yours",
		});
	});

	it("takes an answer it can't read as not ended", () => {
		expect(holdEndedFrom('{"Ok":"Done"}')).toEqual({
			ok: false,
			reason: "the node answered what this harness can't read",
		});
	});

	it("says so where no node answers", async () => {
		expect(await endHeldAt(join(root, "none.sock"), "h1")).toEqual({
			ok: false,
			reason: "no mycelium node answered",
		});
	});

	it("says so where the node takes the ask and answers nothing in time", async () => {
		const socket = await serving(() => undefined);
		expect(await endHeldAt(socket, "h1", 50)).toEqual({
			ok: false,
			reason: "the node took the ask and answered nothing within 0.05 s",
		});
	});
});
