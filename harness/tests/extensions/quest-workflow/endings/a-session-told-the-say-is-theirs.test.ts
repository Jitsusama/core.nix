/**
 * The close of a hypha reads the one judge of whose its work is that
 * a session's own end reads (lib/mesh/whose-work.ts), and what that
 * end told the session.
 *
 * On 18 December 2026 a session told by mesh_end that the person had
 * their say first called `hypha autolyse` on its own hypha three
 * minutes on, and it sealed: nothing else was open, and the seal asked
 * its own question of the record. So a session so told has their say
 * open on its hypha until it says it carries on, and a line it writes
 * into its record since makes the hypha no cell's.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { flowFolder } from "../../../../lib/mesh/own-flow.ts";
import { keepTold, type ToldTheirs } from "../../../../lib/mesh/remains.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { refused, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

const AT = 1_796_763_809_000;

/** What a node answers of a kept start it counted toward nobody. */
const NOBODYS = JSON.stringify({
	Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: AT + 40 } },
});

/** What a node answers of a kept start the person asked. */
const PERSONS = JSON.stringify({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: "unknown",
			at: AT + 40,
			asked: { by: "person", at: AT, words: "a".repeat(64), from: "home" },
		},
	},
});

/** Why a session says it closes a hypha. */
const WHY = "no longer wanted";

aHomeEachCase("told-theirs-");
useStandInNode();

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "told-theirs-hyphae-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/**
 * A session whose log holds `lines` of the person's, the hypha it
 * makes by `title`, and what its own end keeps of telling it the say
 * is theirs.
 */
async function made(lines: readonly string[], title = "Calm Water") {
	const { state, ctx, act, row } = theirSession(root, lines, true);
	const readme = (
		succeeded(await act({ action: "create", title })).details as {
			path: string;
		}
	).path;
	const id = state.questId ?? "";
	const here = (ctx.sessionManager as SessionManager).getSessionId();
	const told = (over: Partial<ToldTheirs> = {}) =>
		keepTold(flowFolder(), here, {
			at: "2026-12-18T02:53:39.000Z",
			named: "person",
			quest: id,
			serves: false,
			carried: false,
			...over,
		});
	const names = (asker: string) =>
		writeFileSync(
			readme,
			readFileSync(readme, "utf8").replace(/^id: /mu, `asker: ${asker}\nid: `),
		);
	return { state, act, row, id, told, names };
}

/** Name the stand-in node, which answers `answer`, as this session's own. */
async function onAWorker(answer: string) {
	await node(() => [answer]);
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));
}

describe("a hypha of the person's whose session was told they have their say before it ends", () => {
	it("does not seal on the session's word with nothing else open, and raises no row", async () => {
		const { state, act, row, id, told } = await made(["mend the far gate"]);
		told();

		const held = refused(await act({ action: "conclude", id })).guidance;

		expect(held).toContain("The person asked for the hypha Calm Water");
		expect(held).toContain(
			"the person's say on this session's end, which mesh_end told it is theirs first",
		);
		expect(held, "the way it can take").toContain("call mesh_end again");
		expect(state.questStatus).not.toBe("concluded");
		expect(row(), "no row is raised by a call with no reason").toBeUndefined();
	});

	it("seals as it did where the session was never told", async () => {
		const { state, act, id } = await made(["mend the far gate"]);

		succeeded(await act({ action: "conclude", id }));

		expect(state.questStatus).toBe("concluded");
	});

	it("seals once the session has said it carries on, with nothing open", async () => {
		const { state, act, id, told } = await made(["mend the far gate"]);
		told({ carried: true });

		succeeded(await act({ action: "conclude", id }));

		expect(state.questStatus).toBe("concluded");
	});

	it("reads no telling kept for another hypha", async () => {
		const { state, act, id, told } = await made(["mend the far gate"]);
		told({ quest: "QEST-20261214-TERN22" });

		succeeded(await act({ action: "conclude", id }));

		expect(state.questStatus).toBe("concluded");
	});
});

describe("a hypha whose record named nobody when its session was told the say is theirs", () => {
	it("is held for their word once the session writes an asker line, and says a line frees nothing alone", async () => {
		await onAWorker(NOBODYS);
		const { state, act, row, id, told, names } = await made([]);
		told({ named: "nobody" });
		names("CELL42");

		const held = await act({ action: "retire", id, reason: WHY });

		expect(refused(held).guidance).toContain(
			"mesh_end told this session so as it meant to end, and a line written into its record since frees nothing alone",
		);
		expect(state.questStatus).not.toBe("retired");
		expect(row()?.asked).toContain(
			"since its session was told you have your say before it ends",
		);
	});

	it("retires on the session's word once its record names a cell, where it was never told", async () => {
		await onAWorker(NOBODYS);
		const { state, act, row, id, names } = await made([]);
		names("CELL42");

		succeeded(await act({ action: "retire", id, reason: WHY }));

		expect(state.questStatus).toBe("retired");
		expect(row()).toBeUndefined();
	});
});

describe("a hypha whose record names nobody and whose title says which session it serves", () => {
	const TITLE = "Probe Log for Session CELL42";

	it("retires on the session's word on a worker machine, and raises no row", async () => {
		await onAWorker(NOBODYS);
		const { state, act, row, id } = await made([], TITLE);

		succeeded(await act({ action: "retire", id, reason: WHY }));

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row rang them over a cell's probe").toBeUndefined();
	});

	it("is held for their word where its node says the person asked the session's start", async () => {
		await onAWorker(PERSONS);
		const { state, act, row, id } = await made([], TITLE);

		const held = await act({ action: "retire", id, reason: WHY });

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("retired");
		expect(row()?.asked).toContain("since you asked for this hypha");
	});

	it("retires on the session's word on a machine with no node to ask", async () => {
		const { state, act, id } = await made([], TITLE);

		succeeded(await act({ action: "retire", id, reason: WHY }));

		expect(state.questStatus).toBe("retired");
	});
});
