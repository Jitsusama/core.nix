/**
 * A session told the person has their say first is not freed of it by
 * putting its hypha down. On 18 December 2026 two sessions told so
 * each retracted seconds on and laid no row; one called mesh_end
 * again and was closed as a session on no hypha.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { questsListed } from "../../../lib/mesh/open-on-quest.ts";
import {
	keepRowLaid,
	keepTold,
	type ToldTheirs,
	toldOnAny,
} from "../../../lib/mesh/remains.ts";
import {
	heldPutDown,
	hyphaStands,
	type PutDown,
} from "../../../lib/mesh/told-put-down.ts";

const SESSION = "skiff-session";
const HYPHA = "QEST-20261214-SKIFF1";
const OTHER = "QEST-20261214-TERN22";

let dir = "";
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "told-put-down-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** The session, told on {@link HYPHA} as `over` says, and what is read of it now. */
function told(
	over: Partial<ToldTheirs> = {},
	now: Partial<PutDown> = {},
): PutDown {
	keepTold(dir, SESSION, {
		at: "2026-12-18T17:06:12.000Z",
		named: "person",
		quest: HYPHA,
		serves: false,
		carried: false,
		...over,
	});
	return {
		dir,
		session: SESSION,
		quest: undefined,
		stands: async () => "open",
		extendedByAnother: async () => false,
		...now,
	};
}

describe("a session told the person has their say first that put its hypha down", () => {
	it("is held as if it still extended it, and told to take it up again", async () => {
		const said = await heldPutDown(told());

		expect(said).toMatch(
			/^Nothing ended: the record of SKIFF1, the hypha this session put down, says the person asked for its work, and nothing it holds is known to have reached them, so they have their say first, once, from one row\. /u,
		);
		expect(said).toContain(
			"Putting a hypha down frees no end: their say holds this session while no other session extends SKIFF1.",
		);
		expect(said).toContain(
			"Extend it again with the hypha tool (action `extend`, id SKIFF1), then call mesh_end again with `undelivered` saying in plain words they can read cold",
		);
	});

	it("is held on whatever hypha it extends since", async () => {
		const said = await heldPutDown(told({}, { quest: OTHER }));

		expect(said).toContain("SKIFF1, the hypha this session put down");
	});

	it("is told the row it laid is read from the hypha it was laid for", async () => {
		const of = told();
		keepRowLaid(dir, SESSION, "2026-12-18T17:08:00.000Z", "person");

		const said = await heldPutDown(of);

		expect(said).toContain(
			"The row laid for their say at 17:08Z is read only from that hypha: extend it again with the hypha tool (action `extend`, id SKIFF1), then call mesh_end again, which reads whether they settled it.",
		);
		expect(said).not.toContain("`undelivered`");
	});

	it("says what it was told where its record named no person", async () => {
		const said = await heldPutDown(told({ named: "cell", held: "line" }));

		expect(said).toMatch(
			/^Nothing ended: this session was told that the person has their say first, once, from one row, on the work of SKIFF1, the hypha it has since put down, and nothing that hypha holds is known to have reached them\. /u,
		);
		expect(said).toContain("Putting a hypha down frees no end");
	});

	it("goes by the usual road while it still extends the hypha", async () => {
		expect(await heldPutDown(told({}, { quest: HYPHA }))).toBeUndefined();
	});

	it("is held by nothing where it was never told", async () => {
		const never: PutDown = {
			dir,
			session: SESSION,
			quest: undefined,
			stands: async () => "open",
			extendedByAnother: async () => false,
		};

		expect(await heldPutDown(never)).toBeUndefined();
	});

	it("is freed once another session extends the hypha, for good", async () => {
		const taken = told({}, { extendedByAnother: async () => true });

		expect(await heldPutDown(taken)).toBeUndefined();
		expect(toldOnAny(dir, SESSION), "it is told no longer").toBeUndefined();
		expect(
			await heldPutDown({ ...taken, extendedByAnother: async () => false }),
			"a tip that left again holds it no more",
		).toBeUndefined();
	});

	it("is freed where the hypha is sealed, or this machine holds none of it", async () => {
		expect(
			await heldPutDown(told({}, { stands: async () => "sealed" })),
		).toBeUndefined();
		expect(
			await heldPutDown(told({}, { stands: async () => "absent" })),
		).toBeUndefined();
	});
});

describe("how a hypha stands on this machine", () => {
	/** A hypha's README under `dir`, with `status`. */
	function record(id: string, status: string): void {
		mkdirSync(join(dir, id), { recursive: true });
		writeFileSync(
			join(dir, id, "README.md"),
			`---\nid: ${id}\nkind: quest\nparent: null\nstatus: ${status}\npriority: active\nrank: 1\nstarted: 2026-12-14\nupdated: 2026-12-14\n---\n# ${id}\n`,
		);
	}

	it("is open while its record is neither concluded nor retired", () => {
		record(HYPHA, "active");
		record(OTHER, "paused");

		expect(hyphaStands(questsListed(dir), HYPHA)).toBe("open");
		expect(hyphaStands(questsListed(dir), OTHER)).toBe("open");
	});

	it("is sealed once it is concluded or retired", () => {
		record(HYPHA, "concluded");
		record(OTHER, "retired");

		expect(hyphaStands(questsListed(dir), HYPHA)).toBe("sealed");
		expect(hyphaStands(questsListed(dir), OTHER)).toBe("sealed");
	});

	it("is absent where the machine holds no record of it", () => {
		record(OTHER, "active");

		expect(hyphaStands(questsListed(dir), HYPHA)).toBe("absent");
	});

	it("is read as open where the hyphae could not be read", () => {
		expect(hyphaStands(undefined, HYPHA)).toBe("open");
	});
});
