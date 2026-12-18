/**
 * The older addresses this session's peer goes on answering to: those
 * of a hypha whose record lists it, or the session its log rolled
 * from, and none its last presence held that no record bears out.
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { localPeer } from "../../../lib/mesh/peer.ts";
import { presenceFileName } from "../../../lib/mesh/presence.ts";
import {
	presence,
	rootEachTest,
	session,
	surroundingsAt,
} from "./presence/support/presences.ts";

const root = rootEachTest("mesh-answers-own-");

/** The hypha this session extends, one it never did, and one it once did. */
const OWN = "QEST-20261021-7M6JKG";
const STRAY = "QEST-20261218-ZQ7K2M";
const ONCE = "QEST-20261020-AF7P9P";
/** The session that extended the stray hypha, and has ended. */
const ENDED = "01a28a8e-d498-73c9-b6d9-0dc74e01fc64";
/** How long after a look the records are looked at again. */
const A_LOOK_MS = 60_000;

/** Write hypha `id`'s README, listing `listed` and saying `prose` under it. */
function hypha(id: string, listed: readonly string[], prose = ""): string {
	const dir = join(root(), "quests", id);
	mkdirSync(dir, { recursive: true });
	const sessions =
		listed.length === 0
			? "sessions: []"
			: `sessions:\n${listed.map((one) => `  - id: ${one}`).join("\n")}`;
	writeFileSync(
		join(dir, "README.md"),
		`---\nid: ${id}\n${sessions}\n---\n# ${id}\n\n${prose}\n`,
	);
	return dir;
}

/** A hypha's words naming this session, as a seed that asks for its wake does. */
const NAMING = `Parked by adding its session id on a line: \`${session}\`.`;

/** This session extends its own hypha, as its record and that hypha's say. */
function extendingItsOwn(): void {
	hypha(OWN, [session]);
	mkdirSync(join(root(), "sessions"), { recursive: true });
	writeFileSync(
		join(root(), "sessions", `${session}.json`),
		JSON.stringify({ quest: OWN }),
	);
}

/** Leave this session's last presence answering to `addresses`, as one parked leaves it. */
function lastAnsweredTo(addresses: readonly string[], of = session): void {
	surroundingsAt(root()).presences.publish(
		presence({
			session: of,
			addresses: [...addresses],
			state: "parked",
			at: new Date().toISOString(),
		}),
	);
}

/** What its presence file lists, as a node reads it. */
const listed = (of = session): unknown =>
	JSON.parse(
		readFileSync(join(root(), "presence", presenceFileName(of)), "utf8"),
	).addresses;

/** A peer made at `clock`, with what it was told it let go. */
function woken(clock = { at: Date.now() }, over = {}) {
	const letGo: string[][] = [];
	const peer = localPeer({
		...surroundingsAt(root()),
		now: () => clock.at,
		onLetGo: (addresses) => letGo.push([...addresses]),
		...over,
	});
	return { peer, letGo };
}

const own = sessionAddress(session);

describe("a parked session woken beside a hypha it never extended", () => {
	// 18 December: the hypha's own session had ended, so nobody signed
	// with its address, and its summary named the parked session's id.
	it("answers to its own hypha and itself, and never to that one", async () => {
		extendingItsOwn();
		hypha(STRAY, [ENDED], NAMING);
		hypha(ONCE, [session]);
		lastAnsweredTo(["7M6JKG", own]);

		const { peer, letGo } = woken();

		// The records are read off the thread: the hypha it once extended
		// is found by the same reading that passes the stray one by.
		await vi.waitFor(() => expect(peer.addresses).toContain("AF7P9P"));
		expect(peer.addresses).toEqual(["7M6JKG", "AF7P9P", own]);
		expect(listed()).toEqual(["7M6JKG", "AF7P9P", own]);
		expect(letGo, "it held nothing to let go").toEqual([]);
	});

	it("takes it at no look after, whoever comes and goes", async () => {
		extendingItsOwn();
		hypha(STRAY, [ENDED], NAMING);
		hypha(ONCE, [session]);
		lastAnsweredTo(["7M6JKG", own]);
		const clock = { at: Date.now() };
		const { peer } = woken(clock);
		await vi.waitFor(() => expect(peer.addresses).toContain("AF7P9P"));
		const presences = surroundingsAt(root()).presences;

		presences.publish(presence({ session: ENDED, addresses: ["ZQ7K2M"] }));
		clock.at += A_LOOK_MS;
		peer.refresh();
		presences.forget(ENDED);
		clock.at += A_LOOK_MS;
		peer.refresh();

		expect(peer.addresses).toEqual(["7M6JKG", "AF7P9P", own]);
	});
});

describe("an address its last presence held that no record bears out", () => {
	it("is let go as the peer is made, before anything is read under it, and said once", () => {
		extendingItsOwn();
		hypha(STRAY, [ENDED], NAMING);
		lastAnsweredTo(["7M6JKG", "ZQ7K2M", own]);
		const clock = { at: Date.now() };

		const { peer, letGo } = woken(clock);

		expect(peer.addresses).toEqual(["7M6JKG", own]);
		expect(listed()).toEqual(["7M6JKG", own]);
		expect(letGo).toEqual([["ZQ7K2M"]]);
		clock.at += A_LOOK_MS;
		peer.refresh();
		expect(letGo, "said once").toHaveLength(1);
	});

	it("is let go where its hypha lists others and never this session", () => {
		extendingItsOwn();
		hypha(STRAY, [ENDED]);
		lastAnsweredTo(["7M6JKG", "ZQ7K2M", own]);

		expect(woken().peer.addresses).toEqual(["7M6JKG", own]);
	});

	it("stands where a peer that throws at the telling made it", () => {
		extendingItsOwn();
		hypha(STRAY, [ENDED], NAMING);
		lastAnsweredTo(["7M6JKG", "ZQ7K2M", own]);

		const peer = localPeer({
			...surroundingsAt(root()),
			onLetGo: () => {
				throw new Error("no log to write to");
			},
		});

		expect(peer.addresses, "let go all the same").toEqual(["7M6JKG", own]);
	});
});

describe("an address its last presence held that a record bears out", () => {
	it("is kept where its hypha lists this session", () => {
		extendingItsOwn();
		hypha(ONCE, [ENDED, session]);
		lastAnsweredTo(["7M6JKG", "AF7P9P", own]);

		const { peer, letGo } = woken();

		expect(peer.addresses).toEqual(["7M6JKG", "AF7P9P", own]);
		expect(letGo).toEqual([]);
	});

	it("is kept where another machine's file beside the README lists it", () => {
		extendingItsOwn();
		const dir = hypha(ONCE, []);
		mkdirSync(join(dir, "attachments"), { recursive: true });
		writeFileSync(
			join(dir, "attachments", "sessions-from-skiff.json"),
			JSON.stringify({ sessions: [{ id: session }], gone: [] }),
		);
		lastAnsweredTo(["7M6JKG", "AF7P9P", own]);

		expect(woken().peer.addresses).toEqual(["7M6JKG", "AF7P9P", own]);
	});

	it("is let go where a machine's file says it took the session out", () => {
		extendingItsOwn();
		const dir = hypha(ONCE, [session]);
		mkdirSync(join(dir, "attachments"), { recursive: true });
		writeFileSync(
			join(dir, "attachments", "sessions-from-skiff.json"),
			JSON.stringify({ sessions: [], gone: [session] }),
		);
		lastAnsweredTo(["7M6JKG", "AF7P9P", own]);

		expect(woken().peer.addresses).toEqual(["7M6JKG", own]);
	});
});

describe("an address its last presence held whose record is not at hand", () => {
	it("is kept while this machine holds no such hypha, and nothing is said", () => {
		extendingItsOwn();
		lastAnsweredTo(["7M6JKG", "ZQ7K2M", own]);
		const clock = { at: Date.now() };

		const { peer, letGo } = woken(clock);
		clock.at += A_LOOK_MS;
		peer.refresh();

		expect(peer.addresses).toEqual(["7M6JKG", "ZQ7K2M", own]);
		expect(letGo).toEqual([]);
	});

	it("is let go at the look after the record comes, where that lists it nowhere", () => {
		extendingItsOwn();
		lastAnsweredTo(["7M6JKG", "ZQ7K2M", own]);
		const clock = { at: Date.now() };
		const { peer, letGo } = woken(clock);

		hypha(STRAY, [ENDED], NAMING);
		clock.at += A_LOOK_MS;
		peer.refresh();

		expect(peer.addresses).toEqual(["7M6JKG", own]);
		expect(letGo).toEqual([["ZQ7K2M"]]);
	});

	it("is kept for good once the record comes and lists it", () => {
		extendingItsOwn();
		lastAnsweredTo(["7M6JKG", "AF7P9P", own]);
		const clock = { at: Date.now() };
		const { peer, letGo } = woken(clock);

		const dir = hypha(ONCE, [session]);
		clock.at += A_LOOK_MS;
		peer.refresh();
		rmSync(dir, { recursive: true });
		clock.at += A_LOOK_MS;
		peer.refresh();

		expect(peer.addresses).toEqual(["7M6JKG", "AF7P9P", own]);
		expect(letGo).toEqual([]);
	});

	// A share lays a record in steps: its folder, then its README whole.
	it("is kept while the README is not there or can't be read, and judged once it can", () => {
		extendingItsOwn();
		mkdirSync(join(root(), "quests", STRAY), { recursive: true });
		lastAnsweredTo(["7M6JKG", "ZQ7K2M", own]);
		const clock = { at: Date.now() };
		const { peer, letGo } = woken(clock);
		expect(peer.addresses, "no README yet").toContain("ZQ7K2M");

		writeFileSync(
			join(root(), "quests", STRAY, "README.md"),
			"---\nsessions:\n  - id: [cut",
		);
		clock.at += A_LOOK_MS;
		peer.refresh();
		expect(peer.addresses, "cut short").toContain("ZQ7K2M");

		hypha(STRAY, [ENDED], NAMING);
		clock.at += A_LOOK_MS;
		peer.refresh();
		expect(peer.addresses).toEqual(["7M6JKG", own]);
		expect(letGo).toEqual([["ZQ7K2M"]]);
	});
});

describe("a session whose log rolled over from another", () => {
	const ROLLED = "01a19244-0000-7000-8000-00000r011ed0";
	const rolled = sessionAddress(ROLLED);

	it("keeps what that one held where the record lists that one, and no more", () => {
		hypha(ONCE, [session]);
		hypha(STRAY, [ENDED], NAMING);
		lastAnsweredTo(["AF7P9P", "ZQ7K2M", own]);

		const { peer, letGo } = woken(undefined, {
			session: ROLLED,
			previous: session,
		});

		expect(peer.addresses).toEqual(["AF7P9P", own, rolled]);
		expect(listed(ROLLED)).toEqual(["AF7P9P", own, rolled]);
		expect(letGo).toEqual([["ZQ7K2M"]]);
	});
});
