/**
 * This session's peer says its quest's mission, what its cell is for
 * and what ends it, in the five keys a node reads, and leaves the key
 * out, never null, where its quest states none.
 */
import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-mission-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const LOOP = "QEST-20261212-MISSIO";
const PURPOSE = "Keep the kestrel's cache within its bound";
const UNTIL = "the cache holds a week under its bound";
const AT = "2026-12-12T20:00:00.000Z";
const BY = `mission-by: cell\nmission-at: ${AT}\nmission-changes: 0\n`;
const STATED = `purpose: ${PURPOSE}\ndone-when: ${UNTIL}\n${BY}`;
/** A credential's shape, made here so no file holds one. */
const TOKEN = `ghp_${"a1B2".repeat(9)}`;
const readme = (extra = "", status = "active") =>
	`---\nid: ${LOOP}\nkind: quest\nparent: null\nstatus: ${status}\npriority: active\nrank: 1\nstarted: 2026-12-12\nupdated: 2026-12-12\n${extra}---\n# ${LOOP}\n`;
const write = (text: string) => {
	mkdirSync(join(root, "quests", LOOP), { recursive: true });
	writeFileSync(join(root, "quests", LOOP, "README.md"), text);
	mkdirSync(join(root, "sessions"), { recursive: true });
	writeFileSync(
		join(root, "sessions", `${session}.json`),
		JSON.stringify({ quest: LOOP }),
	);
};
/** The presence file as the node reads it, not read back through presence. */
const kept = (): Record<string, unknown> => {
	try {
		return JSON.parse(
			readFileSync(join(root, "presence", `${session}.json`), "utf8"),
		);
	} catch {
		return {};
	}
};
/** What a peer on `text`'s quest says of its mission, as the node reads it. */
const said = (text: string) => {
	write(text);
	localPeer(surroundingsAt(root));
	return kept();
};
/** What a presence saying `mission` reads back as, through presence. */
const readBack = (mission: unknown) => {
	const dir = join(root, "presence");
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "s-1.json"),
		JSON.stringify({ ...presence({ at: new Date().toISOString() }), mission }),
	);
	return createPresences(dir).of("s-1");
};

describe("the mission this session's peer says its quest states", () => {
	it("says what its cell is for and what ends it, in the node's five keys", () => {
		expect(said(readme(STATED)).mission).toEqual({
			purpose: PURPOSE,
			end: { when: UNTIL },
			by: "cell",
			at: AT,
			changes: 0,
		});
	});

	it("says a cell with no end by design as what it stands as", () => {
		const standing = `purpose: ${PURPOSE}\nstanding: keeper\nmission-by: starter\nmission-at: ${AT}\nmission-changes: 2\n`;

		expect(said(readme(standing)).mission).toEqual({
			purpose: PURPOSE,
			end: { standing: "keeper" },
			by: "starter",
			at: AT,
			changes: 2,
		});
	});

	it("leaves the key out, never null, where its quest states none", () => {
		const all = said(readme());

		expect(
			[typeof all.session, Object.keys(all).includes("mission")],
			"a presence was written, and it holds no such key",
		).toEqual(["string", false]);
	});

	it.each([
		["a purpose and no end", `purpose: ${PURPOSE}\n${BY}`],
		["an end and no purpose", `done-when: ${UNTIL}\n${BY}`],
		[
			"both ends at once",
			`purpose: ${PURPOSE}\ndone-when: ${UNTIL}\nstanding: keeper\n${BY}`,
		],
		[
			"a purpose past the bound",
			`purpose: ${"a".repeat(241)}\ndone-when: ${UNTIL}\n${BY}`,
		],
		["nobody who stated it", `purpose: ${PURPOSE}\ndone-when: ${UNTIL}\n`],
	])("says nothing rather than a part, of %s", (_what, extra) => {
		const all = said(readme(extra));

		expect([typeof all.session, Object.keys(all).includes("mission")]).toEqual([
			"string",
			false,
		]);
	});

	it("says its words with no unseen character among them, as every peer reads them", () => {
		const unseen = `purpose: Keep the kestrel's\u202Ecache within its bound\ndone-when: the cache holds\u{E0049} a\u200Bweek under its bound\n${BY}`;

		expect(said(readme(unseen)).mission).toMatchObject({
			purpose: PURPOSE,
			end: { when: UNTIL },
		});
	});

	it("says a credential a hand wrote into its README as its kind alone", () => {
		const stated = `purpose: Rotate ${TOKEN} sooner\ndone-when: ${UNTIL}\n${BY}`;

		expect(said(readme(stated)).mission).toMatchObject({
			purpose: "Rotate [secret scrubbed: GitHub token] sooner",
		});
	});

	it("says nothing of a mission whose purpose is unseen characters alone", () => {
		const all = said(
			readme(`purpose: "\u200B\u200B"\ndone-when: ${UNTIL}\n${BY}`),
		);

		expect([typeof all.session, Object.keys(all).includes("mission")]).toEqual([
			"string",
			false,
		]);
	});

	it("says a purpose at the very bound, and none of one twice it in bytes", () => {
		const atBound = said(
			readme(`purpose: ${"a".repeat(240)}\ndone-when: ${UNTIL}\n${BY}`),
		).mission;
		const twice = said(
			readme(`purpose: ${"\u00E9".repeat(240)}\ndone-when: ${UNTIL}\n${BY}`),
		);

		expect([atBound, Object.keys(twice).includes("mission")]).toEqual([
			expect.objectContaining({ purpose: "a".repeat(240) }),
			false,
		]);
	});

	it("stops saying it at the read after its quest is kept home", () => {
		write(readme(STATED));
		const peer = localPeer(surroundingsAt(root));
		const before = Object.keys(kept()).includes("mission");
		write(readme(`documents: home\n${STATED}`));
		peer.refresh();

		expect([
			before,
			kept().quest,
			Object.keys(kept()).includes("mission"),
		]).toEqual([true, LOOP, false]);
	});

	it("says none on no quest", () => {
		localPeer(surroundingsAt(root));

		expect([
			typeof kept().session,
			Object.keys(kept()).includes("mission"),
		]).toEqual(["string", false]);
	});

	it("says none of a quest kept home, whose words stay home", () => {
		const all = said(readme(`documents: home\n${STATED}`));

		expect(
			[all.quest, Object.keys(all).includes("mission")],
			"its quest's id alone",
		).toEqual([LOOP, false]);
	});

	it("still says it once its quest is sealed, since what it was for stays true", () => {
		expect(said(readme(STATED, "concluded")).mission).toMatchObject({
			purpose: PURPOSE,
		});
	});

	it("says it from the read after its quest states it, and anew after that", () => {
		write(readme());
		const peer = localPeer(surroundingsAt(root));
		const before = Object.keys(kept()).includes("mission");
		write(readme(STATED));
		peer.refresh();
		const first = kept().mission;
		write(
			readme(
				`purpose: ${PURPOSE}\nstanding: owner\nmission-by: cell\nmission-at: 2026-12-13T01:00:00.000Z\nmission-changes: 1\n`,
			),
		);
		peer.refresh();

		expect([before, first, kept().mission]).toEqual([
			false,
			{
				purpose: PURPOSE,
				end: { when: UNTIL },
				by: "cell",
				at: AT,
				changes: 0,
			},
			{
				purpose: PURPOSE,
				end: { standing: "owner" },
				by: "cell",
				at: "2026-12-13T01:00:00.000Z",
				changes: 1,
			},
		]);
	});

	it("stops saying it once its session puts the quest down", () => {
		write(readme(STATED));
		const peer = localPeer(surroundingsAt(root));
		const before = Object.keys(kept()).includes("mission");
		writeFileSync(join(root, "sessions", `${session}.json`), "{}");
		peer.refresh();

		expect([before, Object.keys(kept()).includes("mission")]).toEqual([
			true,
			false,
		]);
	});
});

describe("a mission a presence on disk says", () => {
	const whole = {
		purpose: PURPOSE,
		end: { when: UNTIL },
		by: "cell",
		at: AT,
		changes: 0,
	};

	it("is read back as said where it is whole", () => {
		expect(readBack(whole)?.mission).toEqual(whole);
	});

	it("is read back whole at the very bound", () => {
		const most = { ...whole, purpose: "a".repeat(240) };

		expect(readBack(most)?.mission).toEqual(most);
	});

	it("is read back with no unseen character among its words", () => {
		const unseen = {
			...whole,
			purpose: "Keep the kestrel's\u202Ecache within its bound",
			end: { when: "the cache holds\u{E0049} a\u200Bweek under its bound" },
		};

		expect(readBack(unseen)?.mission).toEqual(whole);
	});

	it("is read back with a credential said as its kind alone", () => {
		const read = readBack({ ...whole, purpose: `Rotate ${TOKEN} sooner` });

		expect(read?.mission?.purpose).toBe(
			"Rotate [secret scrubbed: GitHub token] sooner",
		);
	});

	it.each([
		["null", null],
		["a string", PURPOSE],
		["no end", { ...whole, end: undefined }],
		[
			"an end that says both",
			{ ...whole, end: { when: UNTIL, standing: "lead" } },
		],
		["a standing nobody stands as", { ...whole, end: { standing: "boss" } }],
		["a purpose on two lines", { ...whole, purpose: "one\ntwo" }],
		["a purpose past the bound", { ...whole, purpose: "a".repeat(241) }],
		[
			"a purpose within the bound in letters and past it in bytes",
			{ ...whole, purpose: "\u00E9".repeat(240) },
		],
		["a purpose holding an escape", { ...whole, purpose: "one\u001Btwo" }],
		["a purpose of unseen characters alone", { ...whole, purpose: "\u200B" }],
		["an end that is null", { ...whole, end: null }],
		["a when past the bound", { ...whole, end: { when: "a".repeat(241) } }],
		["a when that says nothing", { ...whole, end: { when: "" } }],
		["a when that is no text", { ...whole, end: { when: 7 } }],
		["a by nobody is", { ...whole, by: "peer" }],
		["a time that is none", { ...whole, at: "yesterday" }],
		["a count below nothing", { ...whole, changes: -1 }],
		["a count that is no whole number", { ...whole, changes: 1.5 }],
	])("is read back as none where it is %s", (_what, mission) => {
		const read = readBack(mission);

		expect([read?.session, read?.mission]).toEqual(["s-1", undefined]);
	});
});
