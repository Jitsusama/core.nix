/**
 * Sending to `need` from the fixture's session, the nodes its tests
 * stand it beside, and what every answer it gets must never say, shared
 * by the tests of where a need goes and of what a lost one's refusal
 * points at.
 */

import {
	chmodSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { FIND_WHO_OWNS_IT } from "../../../../extensions/mesh-workflow/tools/need.ts";
import type { Message } from "../../../../lib/mesh/message.ts";
import { needPutIn, notMineOmni } from "../../../../lib/mesh/need-onward.ts";
import { folderTransport } from "../../../../lib/mesh/transport.ts";
import { fixture, fromElsewhere, peer, startSession } from "./mesh.ts";
import { node } from "./node.ts";

/** The fixture's session, 7M6JKG, as the node keeps it. */
export const asker = { key: "cell:7M6JKG", title: "A Web, Not a Funnel" };

/** The live cell most needs are found at, on the mesh as session-c. */
const LIVE = "5HJZ8Z";

/** An owner the node keeps that isn't on the mesh now. */
const OWNER = "J7XHQN";

type Tools = Awaited<ReturnType<typeof startSession>>["tools"];

/** Send through the session's mesh_send, answering its words. */
export async function sending(
	tools: Tools,
	params: Record<string, unknown>,
): Promise<string> {
	const answer = await tools.get("mesh_send")?.execute("call-1", params);
	return answer?.content[0]?.text ?? "";
}

/** Ask a question of `need` about `about`, answering its words. */
export function askingNeed(
	tools: Tools,
	text: string,
	about: string,
): Promise<string> {
	return sending(tools, { to: "need", intent: "question", text, about });
}

/** A tie from the asker to `address`, strong and heard now unless `over` says. */
export function tiedTo(address: string, over: object = {}): object {
	return {
		key: `tie:7M6JKG~${address}`,
		strength: 3,
		heard: Date.now(),
		...over,
	};
}

/**
 * The tools of the fixture's session on a node keeping one live cell,
 * 5HJZ8Z, titled `title`, tied to the asker; `others` adds cells and
 * ties beside it.
 */
export async function besideCell(
	title: string,
	others: { cells?: object[]; ties?: object[] } = {},
): Promise<Tools> {
	peer("session-c", [LIVE], []);
	const env = await node(
		[asker, ...(others.cells ?? []), { key: `cell:${LIVE}`, title }],
		[tiedTo(LIVE), ...(others.ties ?? [])],
	);
	return (await startSession(env)).tools;
}

/**
 * The tools of the fixture's session where the live cell 5HJZ8Z works
 * on `lane` and J7XHQN, titled `owner`, isn't on the mesh now, last
 * heard `heard` and tied once today.
 */
export function besideEndedOwner(
	owner: string,
	lane = "Delivery Lanes",
	heard = Date.now(),
): Promise<Tools> {
	return besideCell(lane, {
		cells: [{ key: `cell:${OWNER}`, title: owner }],
		ties: [tiedTo(OWNER, { strength: 1, heard, today: [0, 1] })],
	});
}

/**
 * A session on a machine whose node's own socket is not its to open:
 * it is given the door alone, which lists `cells` and `ties`.
 */
export async function atADoor(
	cells: object[],
	ties: object[],
	over: NodeJS.ProcessEnv = {},
) {
	const env = await node(cells, ties);
	const door = join(env.XDG_RUNTIME_DIR ?? "", "mycelium", "work.sock");
	return startSession({ MYCELIUM_WORKER_SOCKET: door, ...over });
}

/**
 * A stand-in for the node's program, alone on a PATH: it keeps the
 * door it was run with and what it was asked, and answers that a lane
 * began. Answers the PATH and where it kept what it was asked.
 */
export function standInNode(): { path: string; asked: string } {
	const bin = join(fixture.root, "stand-in-bin");
	const asked = join(bin, "asked");
	mkdirSync(bin, { recursive: true });
	writeFileSync(
		join(bin, "mycelium"),
		`#!/bin/sh\nprintf '%s\\n' "$MYCELIUM_WORKER_SOCKET" "$@" > '${asked}'\nprintf '%s' '{"Ok":{"Sprouted":{"held":"221afaaf","machine":"skiff"}}}'\n`,
	);
	chmodSync(join(bin, "mycelium"), 0o755);
	return { path: bin, asked };
}

/**
 * `from` saying of `need`, one the fixture's session sent, that it is
 * no work of its own, naming `holder` where it knows one. Answers its
 * words.
 */
export function turnedAway(
	need: Message,
	from: string,
	holder?: string,
): string {
	const text = `Not mine: ${from} holds nothing of a carry.`;
	const id = needPutIn(need)?.id ?? "";
	fromElsewhere({
		from,
		to: ["@7M6JKG"],
		intent: "fyi",
		text,
		re: need.id,
		omni: notMineOmni({ id, ...(holder ? { holder } : {}) }),
	});
	return text;
}

/** Whom the one message the session wrote went to. */
export function sentTo(): unknown {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	const [id] = transport.ids();
	return id && transport.read(id)?.to;
}

/** That nothing was written for any peer to read. */
export function expectSentToNobody(): void {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	expect(transport.ids()).toEqual([]);
}

/**
 * That a refusal counts the need as lost, sent to nobody, and points
 * its asker at the owner, found in the census.
 */
export function expectLostToNobody(said: string): void {
	expect(said, "the owner, found in the census").toContain(FIND_WHO_OWNS_IT);
	expect(said).toContain("counted as lost and passed to nobody in its place");
	expectNoBarAbove(said);
	expectSentToNobody();
}

/** Today's file of kept needs, as it was written. */
export function keptNeedFile(): string {
	const [day] = readdirSync(join(fixture.paths.mesh, "needs"));
	return readFileSync(join(fixture.paths.mesh, "needs", day ?? ""), "utf8");
}

/**
 * A refusal is read at the moment a need fails, and says only what to
 * do next, so no refusal says where a need never goes.
 */
export function expectNoBarAbove(said: string): void {
	expect(said).not.toMatch(
		/never sent to an orchestrator|(goes|went) to no orchestrator/,
	);
}
