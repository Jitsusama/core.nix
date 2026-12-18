/**
 * A hypha a cell asked for that is autolysed with lines unticked puts
 * those lines, whole, to that cell by its address, and its sealed
 * record keeps that it did and to whom.
 *
 * On 18 December 2026 three hyphae were sealed in five hours with
 * lines unticked, each record naming an asker whose cell was up, and
 * nobody put the lines to it but the cell that keeps the record of
 * open work, by hand. So the seal puts them itself, in one message,
 * and writes what a reader of the record goes by into the README's
 * front matter: who they were put to, as which message, when and how
 * many. A line the cell ended `(held by ADDRESS)` before it sealed
 * goes as written, is said in the Journey, and has its holder named
 * beside the asker.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type AddressPut,
	announceAddressRoad,
} from "../../../../lib/mesh/address-road.ts";
import type { NeedWent } from "../../../../lib/mesh/need-road.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

aHomeEachCase("unticked-to-asker-");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "unticked-to-asker-hyphae-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** The lines a hypha's README is left with: two unticked, one ticked. */
const LINES = [
	"- [ ] Fit the rudder pin",
	"  before the tide turns",
	"- [x] Paint the hull",
	"- [ ] Check the ferry timetable",
].join("\n");

/** What the mesh answers of a put that went. */
const WENT: NeedWent = {
	sent: true,
	message: "ab12cd34",
	reached: ["SKIFF1"],
	said: "Sent as TERN22.",
};

/**
 * A hypha made in a session the person wrote nothing in, whose record
 * names `asker` and whose README ends on `lines`; the mesh answers a
 * put with `went` or throws it, or the session has no road where it
 * is `off`.
 */
async function made(
	asker: string | undefined,
	lines = LINES,
	went: NeedWent | Error | "off" = WENT,
) {
	const pi = fakePi();
	const puts: AddressPut[] = [];
	if (went !== "off") {
		announceAddressRoad(pi.events, () => async (put) => {
			puts.push(put);
			if (went instanceof Error) throw went;
			return went;
		});
	}
	const { state, act } = theirSession(root, [], true, pi);
	const readme = (
		succeeded(await act({ action: "create", title: "Calm Water" })).details as {
			path: string;
		}
	).path;
	const named = asker === undefined ? "" : `asker: ${asker}\n`;
	writeFileSync(
		readme,
		`${readFileSync(readme, "utf8").replace(/^id: /mu, `${named}id: `)}\n${lines}\n`,
	);
	const id = state.questId ?? "";
	const front = () => readFileSync(readme, "utf8").split("\n---\n")[0] ?? "";
	return { state, act, id, readme, puts, front };
}

describe("a hypha a cell asked for, autolysed with lines unticked", () => {
	it("puts each unticked line whole to that cell, in one message", async () => {
		const { state, act, id, puts } = await made("SKIFF1");

		const said = succeeded(await act({ action: "conclude", id })).message;

		expect(state.questStatus).toBe("concluded");
		expect(puts).toHaveLength(1);
		expect(puts[0]?.to).toBe("SKIFF1");
		expect(puts[0]?.text).toContain(`«Calm Water» (${id})`);
		expect(puts[0]?.text).toContain(
			"- [ ] Fit the rudder pin before the tide turns",
		);
		expect(puts[0]?.text).toContain("- [ ] Check the ferry timetable");
		expect(puts[0]?.text, "a ticked line").not.toContain("Paint the hull");
		expect(said).toContain(
			"Its 2 unticked lines were put whole to SKIFF1, the cell its record says asked for its work (ab12cd34)",
		);
	});

	it("keeps in the sealed record who they were put to, as which message, when and how many", async () => {
		const { act, id, readme, front } = await made("SKIFF1");

		succeeded(await act({ action: "conclude", id }));

		expect(front()).toContain("unticked-put-to: SKIFF1\n");
		expect(front()).toContain("unticked-put-as: ab12cd34\n");
		expect(front()).toMatch(
			/^unticked-put-at: "?\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z"?$/mu,
		);
		expect(front()).toMatch(/^unticked-count: "?2"?$/mu);
		expect(journeyOf(dirname(readme))).toContain(
			"Its 2 unticked lines were put whole to SKIFF1 at the seal (ab12cd34).",
		);
	});

	it("reads the lines of its documents with its README's, each under the file that holds it", async () => {
		const { act, id, readme, puts } = await made("SKIFF1");
		const plans = join(dirname(readme), "plans");
		mkdirSync(plans, { recursive: true });
		writeFileSync(
			join(plans, "PLAN-20261218-TERN22.md"),
			"---\nid: PLAN-20261218-TERN22\n---\n# Moor\n\n- [ ] Splice the mooring line\n\n```\n- [ ] an example of a box\n```\n",
		);

		succeeded(await act({ action: "conclude", id }));

		expect(puts[0]?.text).toMatch(
			/README\.md\n- \[ \] Fit the rudder pin[\s\S]*plans\/PLAN-20261218-TERN22\.md\n- \[ \] Splice the mooring line/u,
		);
		expect(puts[0]?.text, "a box in a fenced block").not.toContain(
			"an example of a box",
		);
	});

	it("says a line the cell says another holds, and names that holder beside the asker", async () => {
		const { act, id, readme, puts, front } = await made(
			"SKIFF1",
			`${LINES} (held by TERN22)\n- [ ] Stow the oars (held by harbour)`,
		);

		succeeded(await act({ action: "conclude", id }));

		expect(puts[0]?.text).toContain(
			"- [ ] Check the ferry timetable (held by TERN22)",
		);
		expect(puts[0]?.text).toContain(
			"A line that ends `(held by ADDRESS)` is one its cell said that cell holds.",
		);
		expect(front(), "a word of an address's length").toContain(
			"unticked-put-to: SKIFF1, TERN22\n",
		);
		expect(front()).toMatch(/^unticked-count: "?3"?$/mu);
		expect(journeyOf(dirname(readme))).toContain(
			"Unticked at the seal, held by TERN22 as its cell said: «Check the ferry timetable (held by TERN22)».",
		);
		expect(journeyOf(dirname(readme))).not.toContain("held by HARBOUR");
	});

	it("seals all the same where the session has no road, says the lines went to nobody and writes no key", async () => {
		const { state, act, id, readme, front } = await made(
			"SKIFF1",
			LINES,
			"off",
		);

		const said = succeeded(await act({ action: "conclude", id })).message;

		expect(state.questStatus).toBe("concluded");
		expect(said).toContain(
			"Its 2 unticked lines were put to nobody: this session is off the mesh, so it has no road to SKIFF1, the cell its record says asked for its work. Say them to SKIFF1 by its address before this session ends.",
		);
		expect(front()).not.toContain("unticked-");
		expect(journeyOf(dirname(readme))).toContain(
			"Its 2 unticked lines were put to nobody at the seal: this session is off the mesh, so it has no road to SKIFF1, the cell its record says asked for its work.",
		);
	});

	it("says what the mesh said where it sent them to nobody", async () => {
		const { act, id, front } = await made("SKIFF1", LINES, {
			sent: false,
			reached: [],
			said: "Not sent: SKIFF1 names no peer\non this mesh.",
		});

		const said = succeeded(await act({ action: "conclude", id })).message;

		expect(said).toContain(
			"Its 2 unticked lines were put to nobody: the mesh did not send them to SKIFF1, the cell its record says asked for its work (Not sent: SKIFF1 names no peer on this mesh.).",
		);
		expect(front()).not.toContain("unticked-");
	});

	it("says they went to nobody where the mesh took them and reached no cell", async () => {
		const { act, id, front } = await made("SKIFF1", LINES, {
			...WENT,
			reached: [],
		});

		const said = succeeded(await act({ action: "conclude", id })).message;

		expect(said).toContain(
			"Its 2 unticked lines were put to nobody: the mesh took them for SKIFF1, the cell its record says asked for its work and reached no cell by that address.",
		);
		expect(front()).not.toContain("unticked-");
	});

	it("seals all the same where the road throws", async () => {
		const { state, act, id } = await made(
			"SKIFF1",
			LINES,
			new Error("the node hung up"),
		);

		const said = succeeded(await act({ action: "conclude", id })).message;

		expect(state.questStatus).toBe("concluded");
		expect(said).toContain("(the node hung up)");
	});

	it("takes off what an earlier seal kept where this one's lines went to nobody", async () => {
		const { act, id, front } = await made(
			"SKIFF1\nunticked-put-to: K3STRL\nunticked-count: 9",
			LINES,
			"off",
		);

		succeeded(await act({ action: "conclude", id }));

		expect(front()).toMatch(/^asker: SKIFF1$/mu);
		expect(front()).not.toContain("unticked-");
	});
});

describe("a hypha autolysed as it was", () => {
	it("puts nothing where no line is unticked", async () => {
		const { act, id, puts, front } = await made(
			"SKIFF1",
			"- [x] Paint the hull",
		);

		const said = succeeded(await act({ action: "conclude", id })).message;

		expect(puts).toEqual([]);
		expect(said).not.toContain("unticked");
		expect(front()).not.toContain("unticked-");
	});

	it("puts nothing where its record names nobody", async () => {
		const { act, id, puts } = await made(undefined);

		succeeded(await act({ action: "conclude", id }));

		expect(puts).toEqual([]);
	});

	it("puts nothing where the person asked for it", async () => {
		const { act, id, puts, front } = await made("person");

		await act({ action: "conclude", id });

		expect(puts).toEqual([]);
		expect(front()).not.toContain("unticked-");
	});

	it("puts nothing where it is regressed", async () => {
		const { state, act, id, puts, front } = await made("SKIFF1");

		succeeded(
			await act({ action: "retire", id, reason: "The ferry stopped running." }),
		);

		expect(state.questStatus).toBe("retired");
		expect(puts).toEqual([]);
		expect(front()).not.toContain("unticked-");
	});

	it("puts nothing where a dry run only says what would change", async () => {
		const { act, id, puts } = await made("SKIFF1");

		await act({ action: "conclude", id, dryRun: true });

		expect(puts).toEqual([]);
	});
});
