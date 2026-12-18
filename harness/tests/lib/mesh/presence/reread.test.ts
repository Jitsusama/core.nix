/**
 * What a presence file replaced keeps of the presence it read as. A
 * node vouches for a far session by moving its file's time alone, so
 * nearly every file in the folder is replaced each minute: 303 of 333
 * on a laptop on 16 December, 130 of them with the very same bytes.
 * Each pi read and parsed them all again, and the parses it had kept
 * for a minute were what its next collection of the whole heap found.
 *
 * A presence is scrubbed as it is parsed, by the credentials the
 * process knows then, so one kept stands only while those do.
 *
 * What is kept is the folder's, not one reader's: on 18 December a
 * session's first answer waited on three parses of the 522 presences a
 * cloud machine held, 146, 167 and 111 ms of its thread, since the
 * mesh's reader, the one asking what the machines run and the one
 * naming who is on a hypha each kept their own.
 */
import { randomBytes } from "node:crypto";
import { mkdtempSync, rmSync, statSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { scrubbedMark } from "../../../../lib/internal/secrets/secrets.ts";
import {
	createPresences,
	type Presence,
	presenceFileName,
	rewritePresence,
} from "../../../../lib/mesh/presence.ts";
import { presence } from "./support/presences.ts";

describe("a presence file replaced", () => {
	let dir: string;
	let path: string;
	const at = "2026-12-16T20:00:00.000Z";
	const footer = {
		drawn: true,
		left: [{ text: "the mesh", rank: 1 }],
		right: [{ text: "12k", rank: 2 }],
	};
	const said = (over: Partial<Presence> = {}): Presence =>
		presence({ session: "s-2", at, footer, ...over });
	/** Moves the file's time alone, as a node does to vouch for a far session. */
	const touch = (minutes: number): void => {
		const when = new Date(Date.parse(at) + minutes * 60_000);
		utimesSync(path, when, when);
	};
	/** Lays a presence as its file, as the session it is of would, at that minute. */
	const publish = (one: Presence, minutes: number): void => {
		createPresences(dir).publish(one);
		touch(minutes);
	};

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "presence-reread-"));
		path = join(dir, presenceFileName("s-2"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
		delete process.env.KESTREL_TOKEN;
	});

	it("reads as the presence it was, once weighed, where its time alone moved", async () => {
		const presences = createPresences(dir);
		publish(said(), 0);
		const [first] = presences.all();
		const laid = statSync(path).ino;

		// The first touch after a publish weighs its words; those after find them.
		touch(1);
		const [weighed] = presences.all();
		touch(2);
		const [touched] = presences.all();
		touch(3);
		const [listed] = await presences.listed();

		expect(first?.session).toBe("s-2");
		expect(statSync(path).ino, "a touch leaves the file it was").toBe(laid);
		expect(weighed).toEqual(first);
		expect(touched).toBe(weighed);
		expect(listed).toBe(weighed);
		expect(presences.of("s-2")).toBe(weighed);
	});

	it("reads as the one presence to every reader of its folder, while it stands", async () => {
		publish(said(), 0);

		const [first] = createPresences(dir).all();
		const [again] = createPresences(dir).all();
		const [listed] = await createPresences(dir).listed();

		expect(first?.session).toBe("s-2");
		expect(again).toBe(first);
		expect(listed).toBe(first);
		expect(createPresences(dir).of("s-2")).toBe(first);
	});

	it("reads as what it now says to a reader made before it changed", () => {
		const before = createPresences(dir);
		publish(said(), 0);
		const [first] = before.all();

		publish(said({ at: "2026-12-16T20:02:00.000Z", worksOn: "its tests" }), 2);
		const [next] = createPresences(dir).all();

		expect(first?.worksOn).toBe("the mesh");
		expect(next?.worksOn).toBe("its tests");
		expect(before.all()[0]).toBe(next);
		expect(before.of("s-2")).toBe(next);
	});

	it("reads as what it now says, where its words changed", () => {
		const presences = createPresences(dir);
		publish(said(), 0);
		const [first] = presences.all();
		touch(1);
		const [weighed] = presences.all();

		publish(said({ at: "2026-12-16T20:02:00.000Z", worksOn: "its tests" }), 2);
		const [next] = presences.all();

		expect(first?.worksOn).toBe("the mesh");
		expect(weighed?.worksOn).toBe("the mesh");
		expect(next?.at).toBe("2026-12-16T20:02:00.000Z");
		expect(next?.worksOn).toBe("its tests");
		expect(next?.footer).toEqual(footer);
	});

	it("is scrubbed of a credential the process learnt after it was read", () => {
		// Made as the case runs, so the repository holds no credential.
		const token = `z9${randomBytes(19).toString("hex")}`;
		const presences = createPresences(dir);
		publish(said({ strip: { now: { text: `sends ${token}`, at } } }), 0);
		presences.all();
		touch(1);
		const [before] = presences.all();
		touch(2);
		const [kept] = presences.all();

		process.env.KESTREL_TOKEN = token;
		touch(3);
		const [after] = presences.all();
		touch(4);
		const [held] = presences.all();

		expect(kept).toBe(before);
		expect(before?.strip?.now?.text).toBe(`sends ${token}`);
		expect(after?.strip?.now?.text).toBe(
			`sends ${scrubbedMark("KESTREL_TOKEN")}`,
		);
		expect(held).toBe(after);
	});

	it("is scrubbed for a reader made after the process learnt a credential", () => {
		const token = `z9${randomBytes(19).toString("hex")}`;
		publish(said({ strip: { now: { text: `sends ${token}`, at } } }), 0);
		const [before] = createPresences(dir).all();
		const shown = before?.strip?.now?.text;

		// The file stands untouched: only what the process knows has moved.
		process.env.KESTREL_TOKEN = token;
		const [after] = createPresences(dir).all();

		expect(shown).toBe(`sends ${token}`);
		expect(after?.strip?.now?.text).toBe(
			`sends ${scrubbedMark("KESTREL_TOKEN")}`,
		);
		expect(createPresences(dir).of("s-2")).toBe(after);
	});

	it("shows a credential learnt between two listings in no answer of the second", async () => {
		const token = `z9${randomBytes(19).toString("hex")}`;
		const sends = { now: { text: `sends ${token}`, at } };
		const shown = (all: Presence[]) => all.map((one) => one.strip?.now?.text);
		const presences = createPresences(dir);
		publish(said({ strip: sends }), 0);
		presences.publish(said({ session: "s-3", strip: sends }));
		const first = shown(presences.all());

		// One file's time moves, as a node vouches; the other stands as it was.
		process.env.KESTREL_TOKEN = token;
		touch(1);
		const scrubbed = `sends ${scrubbedMark("KESTREL_TOKEN")}`;

		expect(first).toEqual([sends.now.text, sends.now.text]);
		expect(shown(presences.all())).toEqual([scrubbed, scrubbed]);
		expect(shown(await presences.listed())).toEqual([scrubbed, scrubbed]);
		expect(presences.of("s-3")?.strip?.now?.text).toBe(scrubbed);
	});

	// A reader answers a touched presence unread, by its inode, birth and
	// size, so no writer here may write one in place.
	it("is laid as a new file by each of this harness's writers", () => {
		const presences = createPresences(dir);
		presences.publish(said());
		const laid = statSync(path).ino;

		presences.publish(said({ worksOn: "its tests" }));
		const published = statSync(path).ino;
		rewritePresence(dir, "s-2", (one) => ({ ...one, worksOn: "the mesh" }));

		expect(published).not.toBe(laid);
		expect(statSync(path).ino).not.toBe(published);
	});
});
