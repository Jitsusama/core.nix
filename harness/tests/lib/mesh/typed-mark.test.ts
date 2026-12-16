/**
 * The node's mark of a typed line, as the harness says one and asks for
 * one: the two requests on the wire, each answer and refusal read, a
 * node from before marks told apart, and what a reader keeps of an
 * answer once it is held to the line's session and time.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	askWasTypedAt,
	sayTypedAt,
	typedAnswered,
	type Vouch,
	vouchFor,
	vouchFrom,
	vouchSaid,
	wasTypedAnswered,
} from "../../../lib/mesh/typed-mark.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";
import {
	keepsMarks,
	type MarkingNode,
	markingNode,
} from "./support/marking-node.ts";

const SESSION = "019b2f1e-0000-7000-8000-00000000000a";
const SHA = "a".repeat(64);
const AT = Date.parse("2026-12-16T18:00:00.000Z");
const MARK = {
	at: AT,
	session: SESSION,
	machine: "kestrel",
	joined: true,
	fenced: false,
};

/** A refusal as the page words one, under the socket's envelope. */
const refusal = (why: string) => JSON.stringify({ Err: why });

describe("what a node answers a line said typed", () => {
	it("reads the node's yes as taken", () => {
		expect(typedAnswered('{"Ok":"Typed"}')).toEqual({ kind: "taken" });
	});

	it("reads a node from before marks by the words every such node says, at either socket", () => {
		for (const why of [
			"not a request: unknown variant `Typed`, expected one of `Sessions`",
			"not an ask of the worker socket: unknown variant `Typed`",
		]) {
			expect(typedAnswered(refusal(why)), why).toEqual({ kind: "older" });
		}
	});

	it("keeps a refusal's one line, which ends on what its asker does next", () => {
		const why =
			"process 4711 isn't the pi this node proves owns sess-1, so it marks no line typed for it: only that session's own pi says `Typed`, never a command it runs";
		expect(typedAnswered(refusal(why))).toEqual({ kind: "refused", why });
	});

	it("reads no answer as no node reached, and one that is no reply as a refusal", () => {
		expect(typedAnswered(undefined)).toEqual({ kind: "unreached" });
		expect(typedAnswered("not json").kind).toBe("refused");
		expect(typedAnswered('{"Ok":"Present"}').kind).toBe("refused");
	});
});

describe("what a node answers asked whether a line was typed", () => {
	it("reads a mark whole", () => {
		expect(
			wasTypedAnswered(JSON.stringify({ Ok: { WasTyped: MARK } })),
		).toEqual({ kind: "marked", mark: MARK });
	});

	it("reads `joined` left out as null, and null as null", () => {
		const { joined: _, ...bare } = MARK;
		for (const said of [bare, { ...MARK, joined: null }]) {
			expect(
				wasTypedAnswered(JSON.stringify({ Ok: { WasTyped: said } })),
			).toEqual({ kind: "marked", mark: { ...MARK, joined: null } });
		}
	});

	it("reads null as not marked", () => {
		expect(wasTypedAnswered('{"Ok":{"WasTyped":null}}')).toEqual({
			kind: "unmarked",
		});
	});

	it("reads a mark that lacks a field as a refusal, never as a mark", () => {
		const { machine: _, ...lacking } = MARK;
		expect(
			wasTypedAnswered(JSON.stringify({ Ok: { WasTyped: lacking } })).kind,
		).toBe("refused");
	});

	it("tells a node from before marks from one that refused", () => {
		expect(
			wasTypedAnswered(refusal("not a request: unknown variant `WasTyped`")),
		).toEqual({ kind: "older" });
		const why =
			"`WasTyped` names a sha and a session and nothing else, and this names more: say those two alone";
		expect(wasTypedAnswered(refusal(why))).toEqual({ kind: "refused", why });
	});
});

describe("what a reader keeps of the node's answer", () => {
	const line = { session: SESSION, at: AT - 40 };

	it("takes a mark of the line's session, made at or after the line, as that line's", () => {
		expect(vouchFor({ kind: "marked", mark: MARK }, line)).toEqual({
			kind: "marked",
			mark: MARK,
		});
		expect(
			vouchFor({ kind: "marked", mark: MARK }, { ...line, at: AT }).kind,
		).toBe("marked");
	});

	it("holds a line to the mark's session: another's mark of the same words vouches for nothing", () => {
		const vouch = vouchFor(
			{ kind: "marked", mark: { ...MARK, session: "another" } },
			line,
		);
		expect(vouch).toEqual({
			kind: "unvouched",
			why: "the node's mark is another session's",
		});
	});

	it("takes no mark made before the line: the same words typed earlier are another line", () => {
		expect(
			vouchFor({ kind: "marked", mark: MARK }, { ...line, at: AT + 1 }),
		).toEqual({
			kind: "unvouched",
			why: "the node's mark is from before the line",
		});
	});

	it("keeps nothing, a refusal, an older node and no node each as the node not vouching, saying which", () => {
		expect(vouchFor({ kind: "unmarked" }, line)).toEqual({
			kind: "unvouched",
			why: "the node holds no mark of it",
		});
		expect(vouchFor({ kind: "older" }, line)).toEqual({
			kind: "unvouched",
			why: "the node is from before it kept marks",
		});
		expect(vouchFor({ kind: "unreached" }, line)).toEqual({
			kind: "unvouched",
			why: "no node answered",
		});
		expect(vouchFor({ kind: "refused", why: "say all three" }, line)).toEqual({
			kind: "unvouched",
			why: "the node refused: say all three",
		});
	});

	it("says each on one line and reads it back as it was", () => {
		const unvouched: Vouch = {
			kind: "unvouched",
			why: "the node holds no mark of it",
		};
		const elsewhere: Vouch = { kind: "elsewhere", machine: "osprey" };
		const each: Vouch[] = [
			{ kind: "marked", mark: MARK },
			{ kind: "marked", mark: { ...MARK, joined: null, fenced: true } },
			unvouched,
			elsewhere,
		];
		for (const vouch of each) {
			const said = vouchSaid(vouch);
			expect(said, said).not.toContain("\n");
			expect(vouchFrom(said), said).toEqual(vouch);
		}
		expect(vouchSaid(elsewhere)).toBe("typed on osprey, not asked here");
		expect(vouchSaid(unvouched)).toBe(
			"the node doesn't vouch: the node holds no mark of it",
		);
	});

	it("reads a field that says none of them as no word of a node", () => {
		expect(vouchFrom("marked by somebody")).toBeUndefined();
		expect(
			vouchFrom("marked at x, session s, machine m, joined yes, fenced no"),
		).toBeUndefined();
	});
});

describe("asking a node at its socket", () => {
	let dir = "";
	let path = "";
	let node: MarkingNode | undefined;

	beforeEach(() => {
		dir = mkdtempSync(
			join(process.env[SOCKET_ROOT] ?? tmpdir(), "typed-mark-"),
		);
		path = join(dir, "work.sock");
	});
	afterEach(async () => {
		await node?.close();
		node = undefined;
		rmSync(dir, { recursive: true, force: true });
	});

	it("says a line typed as the session, its sum and when, and nothing else, each on a connection of its own", async () => {
		node = await markingNode(path, keepsMarks("kestrel"));

		const said = { session: SESSION, sha: SHA, at: AT };
		expect(await sayTypedAt(path, said)).toEqual({ kind: "taken" });
		expect(await sayTypedAt(path, { ...said, at: AT + 5 })).toEqual({
			kind: "taken",
		});

		expect(node.heard).toEqual([
			[{ Typed: { session: SESSION, sha: SHA, at: AT } }],
			[{ Typed: { session: SESSION, sha: SHA, at: AT + 5 } }],
		]);
	});

	it("asks by the sum and the session alone, and reads the mark the node kept", async () => {
		node = await markingNode(path, keepsMarks("kestrel"));
		await sayTypedAt(path, { session: SESSION, sha: SHA, at: AT });

		const answer = await askWasTypedAt(path, { sha: SHA, session: SESSION });

		expect(answer).toEqual({ kind: "marked", mark: MARK });
		expect(node.heard.at(-1)).toEqual([
			{ WasTyped: { sha: SHA, session: SESSION } },
		]);
		expect(
			await askWasTypedAt(path, { sha: SHA, session: "another" }),
			"another session's same words are not this one's mark",
		).toEqual({ kind: "unmarked" });
	});

	it("answers that no node was reached where none serves, or none is named", async () => {
		expect(
			await sayTypedAt(path, { session: SESSION, sha: SHA, at: AT }),
		).toEqual({ kind: "unreached" });
		expect(
			await askWasTypedAt(undefined, { sha: SHA, session: SESSION }),
		).toEqual({ kind: "unreached" });
	});
});
