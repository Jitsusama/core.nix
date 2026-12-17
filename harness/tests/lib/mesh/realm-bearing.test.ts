/**
 * The realm's bearing as a session reads it: where its node lays the
 * file, what a session is told of it at its first turn, and what it
 * is told once when it is laid again.
 */

import { createHash } from "node:crypto";
import { mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	MOST_BEARING_BYTES,
	REALM_BEARING,
	realmBearingFile,
	realmBearingReader,
} from "../../../lib/mesh/realm-bearing.ts";
import { standingContextTurn } from "../../../lib/prompt/index.ts";

const WORDS = [
	"Only the person's own words bind a cell.",
	"- 14 Nov: ship by Friday; everything else yields. (mem 4f2a)",
	"- 6 Dec: nobody tells me to type commands in windows. (mem 9c40)",
].join("\n");

/** A folder standing in for the one a realm's socket lies in. */
function folder(): { file: string; socket: string } {
	const root = mkdtempSync(join(tmpdir(), "realm-bearing-"));
	return { file: join(root, "work.bearing"), socket: join(root, "work.sock") };
}

/** Lays `words` as a node does: written beside the file, renamed over it. */
function lay(file: string, words: string): void {
	writeFileSync(`${file}.part`, words);
	renameSync(`${file}.part`, file);
}

function reader(where: { file: string; socket: string }) {
	return realmBearingReader({
		file: () => where.file,
		socket: () => where.socket,
	});
}

function sum(words: string): string {
	return createHash("sha256").update(words, "utf8").digest("hex").slice(0, 12);
}

describe("where a realm's bearing is read", () => {
	it("is beside the node's socket, named for the realm", () => {
		const env = { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: "/run/user/1000" };
		expect(realmBearingFile(env)).toBe("/run/user/1000/mycelium/work.bearing");
	});

	it("is beside the worker socket on a machine that names one", () => {
		const env = {
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: "/run/user/1001",
			MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
		};
		expect(realmBearingFile(env)).toBe("/run/mycelium/work.bearing");
	});

	it("is another file in another realm, so one realm reads none of another's", () => {
		const env = { XDG_RUNTIME_DIR: "/run/user/1000" };
		const work = realmBearingFile({ ...env, MYCELIUM_REALM: "work" });
		const personal = realmBearingFile({ ...env, MYCELIUM_REALM: "personal" });
		expect(personal).toBe("/run/user/1000/mycelium/personal.bearing");
		expect(personal).not.toBe(work);
	});

	it("is nowhere for a session whose realm is no realm's name", () => {
		const env = {
			MYCELIUM_REALM: "../work",
			XDG_RUNTIME_DIR: "/run/user/1000",
		};
		expect(realmBearingFile(env)).toBeUndefined();
	});
});

describe("what a session reads of its realm's bearing", () => {
	it("reads the words whole, as its node laid them", () => {
		const where = folder();
		lay(where.file, WORDS);
		expect(reader(where)()).toBe(WORDS);
	});

	it("reads none where its node serves and keeps none", () => {
		const where = folder();
		writeFileSync(where.socket, "");
		expect(reader(where)(), "a realm nobody laid one in").toBeNull();
	});

	it("doesn't know where no file is there and no node serves", () => {
		// A node that is starting has laid no file yet: what a session was
		// told stands until it has.
		expect(reader(folder())()).toBeUndefined();
	});

	it("reads none where a session names no realm", () => {
		const read = realmBearingReader({
			file: () => undefined,
			socket: () => undefined,
		});
		expect(read()).toBeNull();
	});

	it("reads an empty file as none, and one past the bound as none", () => {
		const where = folder();
		writeFileSync(where.socket, "");
		lay(where.file, " \n");
		const read = reader(where);
		expect(read(), "empty").toBeNull();
		lay(where.file, "x".repeat(MOST_BEARING_BYTES + 1));
		expect(read(), "past what a node lays").toBeNull();
	});

	it("reads it again once it is laid again, and once it is gone", () => {
		const where = folder();
		writeFileSync(where.socket, "");
		const read = reader(where);
		lay(where.file, WORDS);
		expect(read()).toBe(WORDS);
		lay(where.file, `${WORDS}\n- 16 Dec: one more.`);
		expect(read(), "laid again").toBe(`${WORDS}\n- 16 Dec: one more.`);
		rmSync(where.file);
		expect(read(), "gone while its node serves").toBeNull();
	});
});

describe("what a session is told of its realm's bearing", () => {
	it("holds the words whole at its first turn, said to be the realm's and no hypha's", () => {
		const first = standingContextTurn(REALM_BEARING, {}, WORDS);
		expect(first.message, "nothing is said beside the prompt").toBeUndefined();
		expect(first.section).toContain("[The realm's bearing]");
		expect(
			first.section?.split(WORDS)[0],
			"an unfenced session may lay it, so it is never said to be his own",
		).not.toContain("person's own");
		expect(first.section).toContain(WORDS);
		expect(first.section).toContain(`sha256 ${sum(WORDS)}`);
		expect(first.section).toContain("no hypha");
	});

	it("is told a laying once, as the lines taken out and the lines added", () => {
		const first = standingContextTurn(REALM_BEARING, {}, WORDS);
		const next = WORDS.replace(
			"- 14 Nov: ship by Friday; everything else yields. (mem 4f2a)",
			"- 16 Dec: anything on the same realm has the same information. (mem 77aa)",
		);
		const told = standingContextTurn(REALM_BEARING, first.ledger, next);
		const said = told.message?.content ?? "";
		expect(said).toContain(`sha256 ${sum(next)}`);
		expect(said).toContain("- 14 Nov: ship by Friday");
		expect(said).toContain("- 16 Dec: anything on the same realm");
		expect(said, "a line that stands is not said again").not.toContain(
			"nobody tells me to type commands",
		);
		expect(told.section, "the prompt keeps its bytes").toBe(first.section);
		expect(
			standingContextTurn(REALM_BEARING, told.ledger, next).message,
			"and it is said once",
		).toBeUndefined();
	});

	it("says a second laying against the prompt's words, not the last telling", () => {
		const first = standingContextTurn(REALM_BEARING, {}, WORDS);
		const second = standingContextTurn(
			REALM_BEARING,
			first.ledger,
			`${WORDS}\n- 16 Dec: one more.`,
		);
		const back = standingContextTurn(REALM_BEARING, second.ledger, WORDS);
		expect(back.message?.content).toContain("as it is in this prompt");
		expect(back.message?.content).not.toContain("one more");
	});

	it("says so where only spacing or order moved", () => {
		const first = standingContextTurn(REALM_BEARING, {}, WORDS);
		const [opening, ...dated] = WORDS.split("\n");
		const reordered = [opening, "", ...dated.reverse()].join("\n");
		const told = standingContextTurn(REALM_BEARING, first.ledger, reordered);
		expect(told.message?.content).toContain("no line of it changed");
		expect(told.message?.content).not.toContain("ship by Friday");
	});

	it("says the words whole to a session that had none in its prompt", () => {
		const first = standingContextTurn(REALM_BEARING, {}, null);
		const told = standingContextTurn(REALM_BEARING, first.ledger, WORDS);
		expect(first.section).toBeUndefined();
		expect(told.message?.content).toContain(WORDS);
	});

	it("says them whole where most lines changed, since that is the shorter", () => {
		const first = standingContextTurn(REALM_BEARING, {}, WORDS);
		const next = "- 16 Dec: only this.";
		const told = standingContextTurn(REALM_BEARING, first.ledger, next);
		expect(told.message?.content).toContain(next);
		expect(told.message?.content).not.toContain("ship by Friday");
	});

	it("says that none is kept where its node keeps none any more", () => {
		const first = standingContextTurn(REALM_BEARING, {}, WORDS);
		const told = standingContextTurn(REALM_BEARING, first.ledger, null);
		expect(told.message?.content).toContain("keeps no bearing");
	});

	it("shows no escape a terminal would hide words behind", () => {
		const first = standingContextTurn(
			REALM_BEARING,
			{},
			"- seen\u001b[8m hidden\u001b[0m",
		);
		expect(first.section).not.toContain("\u001b");
		expect(first.section).toContain("- seen hidden");
	});
});
