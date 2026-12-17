/**
 * A README above a carried hypha leaves a machine nothing made only
 * where it names the node's realm as its own: the realm read as the
 * node reads it, the judge a carry asks, where it is asked, and what
 * the chain takes and leaves by it.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	aboveGathered,
	aboveGatheredHere,
	aboveIn,
} from "../../../../lib/internal/carry/above.ts";
import {
	aboveStaysHere,
	heldToRealm,
	NO_REALM_HERE,
	NOT_SHOWN,
	namesAnotherRealm,
	realmChosenIn,
	realmNamedIn,
} from "../../../../lib/internal/carry/above-realm.ts";

const LEAD = "QEST-20260101-LEADQQ";
const HUB = "QEST-20260102-HUBQQQ";
const SEAT = "QEST-20260103-SEATQQ";
const OUTSIDE = "QEST-20260104-OUTSDE";

/** A hypha's README saying `fields` before the rest of its front matter. */
function readme(id: string, fields = ""): string {
	return `---\nid: ${id}\n${fields}kind: quest\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01\n---\n\n# ${id}\n`;
}

/** One that names `realm` as its own, and whatever else `fields` say. */
const of = (realm: string, id: string, fields = "") =>
	readme(id, `realm: ${realm}\n${fields}`);

const reader = (store: Record<string, string>) => (id: string) => store[id];

describe("the realm a README names as its own, read as the node reads it", () => {
	it("is what follows the one line of its front matter that begins realm:", () => {
		expect(realmNamedIn(of("work", SEAT))).toBe("work");
	});

	it("is trimmed of the blanks around it, a line's ending among them", () => {
		expect(realmNamedIn("---\nrealm:work\n---\n")).toBe("work");
		expect(realmNamedIn("--- \t\r\nrealm: \t work \r\n---\r\n")).toBe("work");
	});

	it("is none where the first line doesn't open front matter", () => {
		expect(realmNamedIn(`\n${of("work", SEAT)}`)).toBeUndefined();
		expect(realmNamedIn(` ${of("work", SEAT)}`)).toBeUndefined();
		expect(realmNamedIn(`\uFEFF${of("work", SEAT)}`)).toBeUndefined();
		expect(realmNamedIn("realm: work\n---\n")).toBeUndefined();
		expect(realmNamedIn("")).toBeUndefined();
	});

	it("is none where the front matter never closes", () => {
		expect(realmNamedIn("---\nrealm: work\nid: one\n")).toBeUndefined();
	});

	it("is none where no line says it, or what follows is blank", () => {
		expect(realmNamedIn(readme(SEAT))).toBeUndefined();
		expect(realmNamedIn(readme(SEAT, "realm:\n"))).toBeUndefined();
		expect(realmNamedIn(readme(SEAT, "realm: \t\r\n"))).toBeUndefined();
	});

	it("is none where more than one line says it, alike or not", () => {
		const twice = "realm: work\nrealm: work\n";

		expect(realmNamedIn(readme(SEAT, twice))).toBeUndefined();
		expect(realmNamedIn(of("work", SEAT, "realm: home\n"))).toBeUndefined();
	});

	it("counts only a line that begins so at the left margin", () => {
		expect(realmNamedIn(readme(SEAT, " realm: work\n"))).toBeUndefined();
		expect(realmNamedIn(readme(SEAT, "realms: work\n"))).toBeUndefined();
		expect(realmNamedIn(of("work", SEAT, "  realm: home\n"))).toBe("work");
	});

	it("reads no line past the one that closes the front matter", () => {
		expect(realmNamedIn(`${readme(SEAT)}realm: work\n`)).toBeUndefined();
		expect(realmNamedIn(`${of("work", SEAT)}realm: home\n`)).toBe("work");
	});

	// Read to the letter: the node unquotes nothing and cuts no note, so
	// neither is the name of any realm a node serves.
	it("keeps a quote or a note as part of what is named", () => {
		expect(realmNamedIn(readme(SEAT, 'realm: "work"\n'))).toBe('"work"');
		expect(realmNamedIn(readme(SEAT, "realm: work # mine\n"))).toBe(
			"work # mine",
		);
	});

	// The node's blanks are Unicode's, which a byte order mark is none of.
	it("trims only what the node trims", () => {
		expect(realmNamedIn(readme(SEAT, "realm: work\uFEFF\n"))).toBe(
			"work\uFEFF",
		);
		expect(realmNamedIn(readme(SEAT, "realm: work\u0085\n"))).toBe("work");
		expect(realmNamedIn("---\u0085\nrealm: work\n---\uFEFF\n")).toBeUndefined();
	});

	it("is none where the text holds a NUL, wherever it lies", () => {
		expect(realmNamedIn(`${of("work", SEAT)}a\0b`)).toBeUndefined();
		expect(realmNamedIn(readme(SEAT, "realm: work\0\n"))).toBeUndefined();
	});
});

describe("whether a README says a realm that is not a node's, read as the node reads it", () => {
	/** Those of `readmes` that say a realm that is not tern. */
	const sayingAnother = (readmes: readonly string[]) =>
		readmes.filter((one) => namesAnotherRealm(one, "tern"));

	it("does where a line of its front matter that begins realm: says anything else", () => {
		const each = [
			of("skiff", SEAT),
			of("Tern", SEAT),
			of('"tern"', SEAT),
			of("tern # ours", SEAT),
			readme(SEAT, "realm:\n"),
		];

		expect(sayingAnother(each)).toEqual(each);
	});

	it("does where one line of several says another", () => {
		const both = of("tern", SEAT, "realm: skiff\n");

		expect(sayingAnother([both])).toEqual([both]);
	});

	it("does though the front matter never closes", () => {
		const open = "---\nrealm: skiff\nid: one\n";

		expect(sayingAnother([open])).toEqual([open]);
	});

	it("doesn't where every such line says that realm, or none is there", () => {
		const each = [
			of("tern", SEAT),
			of("tern", SEAT, "realm: tern\n"),
			readme(SEAT),
			readme(SEAT, " realm: skiff\n"),
		];

		expect(sayingAnother(each)).toEqual([]);
	});

	it("doesn't past the line that closes the front matter", () => {
		const below = `${of("tern", SEAT)}realm: skiff\n`;

		expect(sayingAnother([below])).toEqual([]);
	});

	it("doesn't where the text opens no front matter, or holds a NUL", () => {
		const each = [
			"realm: skiff\n---\n",
			`\n${of("skiff", SEAT)}`,
			`${of("skiff", SEAT)}\0`,
			"",
		];

		expect(sayingAnother(each)).toEqual([]);
	});
});

describe("the starter's word a README says chose its hypha's realm", () => {
	const CAME = "realm-chosen-by: launcher\n";

	it("is what follows the one line of its front matter that begins realm-chosen-by:", () => {
		expect(realmChosenIn(of("tern", SEAT, CAME))).toBe("launcher");
		expect(
			realmChosenIn(readme(SEAT, "realm-chosen-by:\t re-open2 \r\n")),
		).toBe("re-open2");
	});

	it("is none where the README says no such line, as one made before it", () => {
		expect(realmChosenIn(of("tern", SEAT))).toBeUndefined();
	});

	it("is none where that can't be told for sure", () => {
		const each = [
			readme(SEAT, `${CAME}realm-chosen-by: sprout\n`),
			readme(SEAT, ` ${CAME}`),
			`---\n${CAME}`,
			`\n${readme(SEAT, CAME)}`,
			`${readme(SEAT, CAME)}\0`,
			`${readme(SEAT)}${CAME}`,
		];

		expect(each.map(realmChosenIn)).toEqual(each.map(() => undefined));
	});

	it("is none where what follows is no starter's word", () => {
		const each = ["", "Launcher", '"launcher"', "launcher # by hand", "a b"];

		expect(
			each.map((by) => realmChosenIn(readme(SEAT, `realm-chosen-by: ${by}\n`))),
		).toEqual(each.map(() => undefined));
	});

	// The node reads a realm from the lines that begin `realm:` alone.
	it("leaves the realm the README names as it was read", () => {
		const both = of("tern", SEAT, CAME);

		expect(realmNamedIn(both)).toBe("tern");
		expect(
			[both].filter((one) => namesAnotherRealm(one, "tern")),
			"saying another realm",
		).toEqual([]);
	});
});

describe("whether a README may leave, held to a node's realm", () => {
	it("may where it names that realm to the letter", () => {
		expect(heldToRealm("work")(of("work", SEAT))).toBeUndefined();
	});

	it("stays where it names another, none, or the realm in other letters", () => {
		const stays = heldToRealm("work");

		expect(stays(of("home", SEAT))).toBe(NOT_SHOWN);
		expect(stays(readme(SEAT))).toBe(NOT_SHOWN);
		expect(stays(of("Work", SEAT))).toBe(NOT_SHOWN);
		expect(stays(of('"work"', SEAT))).toBe(NOT_SHOWN);
		expect(stays(of("work # the realm", SEAT))).toBe(NOT_SHOWN);
		expect(stays(of("work", SEAT, "realm: work\n"))).toBe(NOT_SHOWN);
	});

	it("stays, whatever it names, where the node names no realm", () => {
		const stays = heldToRealm(undefined);

		expect(stays(of("work", SEAT))).toBe(NO_REALM_HERE);
		expect(stays(readme(SEAT))).toBe(NO_REALM_HERE);
	});

	// The node's own words of a refusal tell no asker what to write in a
	// README, and a session reads these.
	it("says why without saying what line would let it go", () => {
		for (const why of [NOT_SHOWN, NO_REALM_HERE]) {
			expect(why).not.toMatch(/realm:|front matter|\bquests?\b/i);
		}
	});
});

describe("the judge a carry from this machine asks of each README above", () => {
	let state: string;
	beforeEach(() => {
		state = mkdtempSync(join(tmpdir(), "above-realm-"));
	});
	afterEach(() => rmSync(state, { recursive: true, force: true }));

	/** A login whose node keeps `kept` as its realm, saying `more`. */
	const login = (kept: string | undefined, more: NodeJS.ProcessEnv = {}) => {
		if (kept !== undefined) {
			mkdirSync(join(state, "mycelium"), { recursive: true });
			writeFileSync(join(state, "mycelium", "realm"), `${kept}\n`);
		}
		return { XDG_STATE_HOME: state, ...more };
	};

	// The trap: a machine made to work is emptied by carries, and a
	// judge there would leave the rules of every hypha that names no realm.
	it("is none on a machine made to work, which is asked nothing", () => {
		const room = login("work", {
			MYCELIUM_REALM: "work",
			MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
		});

		expect(aboveStaysHere(room)).toBeUndefined();
	});

	it("holds each to the session's realm on a machine nothing made", () => {
		const stays = aboveStaysHere(login("home", { MYCELIUM_REALM: "work" }));

		expect(stays?.(of("work", SEAT))).toBeUndefined();
		expect(stays?.(of("home", SEAT))).toBe(NOT_SHOWN);
		expect(stays?.(readme(SEAT))).toBe(NOT_SHOWN);
	});

	it("holds each to the realm the node keeps where the login names none", () => {
		const stays = aboveStaysHere(login("home"));

		expect(stays?.(of("home", SEAT))).toBeUndefined();
		expect(stays?.(of("work", SEAT))).toBe(NOT_SHOWN);
	});

	it("lets none go where no realm is named, or one no node could serve", () => {
		const none = aboveStaysHere(login(undefined));
		const unfit = aboveStaysHere(login("home", { MYCELIUM_REALM: "../home" }));

		expect(none?.(of("work", SEAT))).toBe(NO_REALM_HERE);
		expect(unfit?.(of("../home", SEAT))).toBe(NO_REALM_HERE);
	});

	// A name that is no socket's path is no sign of a machine made to work.
	it("is asked where the worker socket named is no path", () => {
		const stays = aboveStaysHere(
			login("work", { MYCELIUM_WORKER_SOCKET: "yes" }),
		);

		expect(stays?.(readme(SEAT))).toBe(NOT_SHOWN);
	});
});

describe("what a carry takes of the hyphae above one, each held to the realm", () => {
	const stays = heldToRealm("work");

	it("takes the one a README works to where it names the realm", () => {
		const store = {
			[OUTSIDE]: of("work", OUTSIDE),
			[SEAT]: of("work", SEAT, `works-to: ${OUTSIDE}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays)).toEqual({
			above: [{ quest: OUTSIDE, readme: store[OUTSIDE] }],
			left: [],
		});
	});

	it("leaves the one a README works to that names another realm, with why", () => {
		const store = {
			[OUTSIDE]: of("home", OUTSIDE),
			[SEAT]: of("work", SEAT, `works-to: ${OUTSIDE}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays)).toEqual({
			above: [],
			left: [{ quest: OUTSIDE, why: NOT_SHOWN }],
		});
	});

	it("leaves a named orchestrator that names no realm, with why", () => {
		const store = {
			[OUTSIDE]: readme(OUTSIDE, "orchestrates: true\n"),
			[SEAT]: of("work", SEAT, `orchestratedBy: ${OUTSIDE}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays)).toEqual({
			above: [],
			left: [{ quest: OUTSIDE, why: NOT_SHOWN }],
		});
	});

	// A parent is set by one call as the others are, and the walk goes
	// on up from whatever it took, so every README it reaches is asked.
	it("leaves a parent that names another realm, and reads no further up", () => {
		const store = {
			[LEAD]: of("work", LEAD),
			[HUB]: of("home", HUB, `parent: ${LEAD}\n`),
			[SEAT]: of("work", SEAT, `parent: ${HUB}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays)).toEqual({
			above: [],
			left: [{ quest: HUB, why: NOT_SHOWN }],
		});
	});

	it("leaves one of another realm that a README it took names above it", () => {
		const store = {
			[LEAD]: of("home", LEAD),
			[HUB]: of("work", HUB, `parent: ${LEAD}\n`),
			[SEAT]: of("work", SEAT, `works-to: ${HUB}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays)).toEqual({
			above: [{ quest: HUB, readme: store[HUB] }],
			left: [{ quest: LEAD, why: NOT_SHOWN }],
		});
	});

	// As the node asks a hypha's realm before its mark.
	it("says the realm of one that also keeps its documents home", () => {
		const store = {
			[HUB]: of("home", HUB, "documents: home\n"),
			[SEAT]: of("work", SEAT, `parent: ${HUB}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays).left).toEqual([
			{ quest: HUB, why: NOT_SHOWN },
		]);
	});

	it("still leaves one of the realm that keeps its documents home", () => {
		const store = {
			[HUB]: of("work", HUB, "documents: home\n"),
			[SEAT]: of("work", SEAT, `parent: ${HUB}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), stays).left).toEqual([
			{ quest: HUB, why: "it keeps its documents home" },
		]);
	});

	it("takes none where the node names no realm", () => {
		const store = {
			[HUB]: of("work", HUB),
			[SEAT]: of("work", SEAT, `parent: ${HUB}\n`),
		};

		expect(aboveGathered(SEAT, reader(store), heldToRealm(undefined))).toEqual({
			above: [],
			left: [{ quest: HUB, why: NO_REALM_HERE }],
		});
	});

	// The trap again, at the chain: asked nothing, it takes what it took.
	it("takes each whatever realm it names where nothing is asked", () => {
		const store = {
			[LEAD]: readme(LEAD),
			[HUB]: of("home", HUB, `parent: ${LEAD}\n`),
			[SEAT]: of("work", SEAT, `works-to: ${HUB}\n`),
		};

		expect(aboveGathered(SEAT, reader(store))).toEqual({
			above: [
				{ quest: HUB, readme: store[HUB] },
				{ quest: LEAD, readme: store[LEAD] },
			],
			left: [],
		});
	});

	// Where it arrives nothing can tell the sender's realm: shape alone.
	it("asks nothing of a README a done file names where it arrives", () => {
		const named = [
			{ quest: HUB, readme: of("home", HUB) },
			{ quest: LEAD, readme: readme(LEAD) },
		];

		expect(aboveIn(named)).toEqual(named);
	});
});

describe("what a carry takes of the hyphae above one as this machine holds them", () => {
	let root: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "above-realm-here-"));
	});
	afterEach(() => rmSync(root, { recursive: true, force: true }));

	/** Writes `text` as the README in `folder`, made first. */
	const put = (folder: string, text: string) => {
		mkdirSync(folder, { recursive: true });
		writeFileSync(join(folder, "README.md"), text);
	};

	it("leaves a README in the hyphae's root that names another realm", () => {
		const quests = join(root, "quests");
		put(join(quests, SEAT), of("work", SEAT, `works-to: ${OUTSIDE}\n`));
		put(join(quests, OUTSIDE), of("home", OUTSIDE));

		expect(
			aboveGatheredHere(
				quests,
				join(root, "scratches"),
				SEAT,
				heldToRealm("work"),
			),
		).toEqual({ above: [], left: [{ quest: OUTSIDE, why: NOT_SHOWN }] });
	});

	it("leaves a copy an earlier carry laid that names no realm", () => {
		const quests = join(root, "quests");
		const scratches = join(root, "scratches");
		put(join(quests, SEAT), of("work", SEAT, `parent: ${HUB}\n`));
		put(join(scratches, ".above", SEAT, HUB), readme(HUB));

		expect(
			aboveGatheredHere(quests, scratches, SEAT, heldToRealm("work")).left,
		).toEqual([{ quest: HUB, why: NOT_SHOWN }]);
		expect(aboveGatheredHere(quests, scratches, SEAT).left).toEqual([]);
	});
});
