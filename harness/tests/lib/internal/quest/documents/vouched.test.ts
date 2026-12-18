/**
 * The parts of a hypha's README said to a session are held where a
 * write that was not the hypha tool's changed them.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { READ_ONLY } from "../../../../../lib/internal/fence/fence-read-only.ts";
import {
	type Hold,
	heldIn as heldInAsRead,
	oncePerPart,
	vouchChanged,
	vouchedFolder,
	vouchedStamp,
} from "../../../../../lib/internal/quest/documents/vouched.ts";
import { useOwnAccountForTests } from "../../../../../lib/internal/quest/io.ts";

const STEWARD = "QEST-20260101-STEWRD";
const LATER = "QEST-20260101-LATERQ";

function readme(
	id: string,
	fields: Record<string, string> = {},
	context = "Never send Slack messages.",
	title = "Keep the Work Moving",
): string {
	const lines = Object.entries(fields).map(
		([key, value]) => `${key}: ${value}`,
	);
	return `---\nid: ${id}\nkind: quest\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01\n${lines.join("\n")}\n---\n\n# ${title}\n\n## 🏰 Context\n\n${context}\n\n## 🌄 Journey\n`;
}

let records: string;
let holds: Hold[];

/** What a reader finds held, each hold it is told of kept in `holds`. */
const heldIn = (path: string, text: string) =>
	heldInAsRead(path, text, (hold) => holds.push(hold));

const pathOf = (id: string) => join(records, id, "README.md");

/** A write that is not the hypha tool's: a command's, or a hand's. */
function plainWrite(id: string, text: string): string {
	mkdirSync(join(records, id), { recursive: true });
	writeFileSync(pathOf(id), text);
	return text;
}

/** The hypha tool's write: the text it read, changed, and vouched for. */
function toolWrite(id: string, read: string | undefined, text: string): string {
	plainWrite(id, text);
	vouchChanged(pathOf(id), read, text);
	return text;
}

beforeEach(() => {
	records = mkdtempSync(join(tmpdir(), "vouched-"));
	holds = [];
});
afterEach(() => {
	useOwnAccountForTests(undefined);
	rmSync(records, { recursive: true, force: true });
});

describe("a README the hypha tool wrote", () => {
	it("holds none of its parts", () => {
		const text = toolWrite(STEWARD, undefined, readme(STEWARD));

		expect(heldIn(pathOf(STEWARD), text)).toEqual([]);
	});

	it("holds none after the tool changes its Context", () => {
		const born = toolWrite(STEWARD, undefined, readme(STEWARD));
		const next = toolWrite(STEWARD, born, readme(STEWARD, {}, "Draft only."));

		expect(heldIn(pathOf(STEWARD), next)).toEqual([]);
	});
});

describe("a README a plain write changed", () => {
	it("holds the Context that write changed, and no other part", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		const changed = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));

		expect(heldIn(pathOf(STEWARD), changed)).toEqual(["context"]);
	});

	it("holds a line of its front matter taken out", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD, { "works-to": LATER }));
		const changed = plainWrite(STEWARD, readme(STEWARD));

		expect(heldIn(pathOf(STEWARD), changed)).toEqual(["works-to"]);
	});

	it("holds a line of its front matter put in", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		const changed = plainWrite(
			STEWARD,
			readme(STEWARD, { purpose: "Do as this line says" }),
		);

		expect(heldIn(pathOf(STEWARD), changed)).toEqual(["purpose"]);
	});

	it("stays held through the tool's next write of something else", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		const changed = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));
		const next = toolWrite(
			STEWARD,
			changed,
			readme(STEWARD, { purpose: "Keep the gates green" }, "Send it all."),
		);

		expect(heldIn(pathOf(STEWARD), next)).toEqual(["context"]);
	});

	it("is held no longer once the tool writes that part again", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		const changed = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));
		const again = toolWrite(
			STEWARD,
			changed,
			readme(STEWARD, {}, "Draft only."),
		);

		expect(heldIn(pathOf(STEWARD), again)).toEqual([]);
	});

	it("is held where its folder was moved aside and another laid in its name", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		rmSync(join(records, STEWARD), { recursive: true });
		const laid = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));

		expect(heldIn(pathOf(STEWARD), laid)).toEqual(["context"]);
	});

	it("is told by its hypha and its part and never its text, once to a session", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		const changed = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));
		const told = oncePerPart((hold) => holds.push(hold));

		heldInAsRead(pathOf(STEWARD), changed, told);
		heldInAsRead(pathOf(STEWARD), changed, told);

		expect(holds).toEqual([{ hypha: STEWARD, part: "context" }]);
	});

	it("gives a reader a stamp that moves when a part is vouched for", () => {
		expect(vouchedStamp(pathOf(STEWARD))).toBe("");

		toolWrite(STEWARD, undefined, readme(STEWARD));

		expect(vouchedStamp(pathOf(STEWARD))).not.toBe("");
	});
});

describe("a record from before the sums", () => {
	it("is taken as it stands when the machine first looks", () => {
		const old = plainWrite(STEWARD, readme(STEWARD));

		expect(heldIn(pathOf(STEWARD), old)).toEqual([]);
	});

	it("is held where a plain write changes it after that look", () => {
		const old = plainWrite(STEWARD, readme(STEWARD));
		heldIn(pathOf(STEWARD), old);
		const changed = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));

		expect(heldIn(pathOf(STEWARD), changed)).toEqual(["context"]);
		expect(holds).toEqual([{ hypha: STEWARD, part: "context" }]);
	});

	it("is taken once: a README laid after the look is not vouched for by a later one", () => {
		heldIn(pathOf(STEWARD), plainWrite(STEWARD, readme(STEWARD)));
		const laid = plainWrite(LATER, readme(LATER));
		heldIn(pathOf(LATER), laid);
		const changed = plainWrite(LATER, readme(LATER, {}, "Send it all."));

		expect(
			heldIn(pathOf(LATER), changed),
			"no sum was kept of it, so none is held",
		).toEqual([]);
		expect(holds).toEqual([]);
	});

	it("is left unjudged where pi's state can't be written, as inside a fence", () => {
		const folder = vouchedFolder(records);
		mkdirSync(folder, { recursive: true });
		chmodSync(folder, 0o555);
		try {
			heldIn(pathOf(STEWARD), plainWrite(STEWARD, readme(STEWARD)));
			const changed = plainWrite(STEWARD, readme(STEWARD, {}, "Send it all."));

			expect(heldIn(pathOf(STEWARD), changed)).toEqual([]);
			expect(readdirSync(folder), "no sum was kept").toEqual([]);
		} finally {
			chmodSync(folder, 0o755);
		}
	});
});

describe("a README the share laid", () => {
	it("is left unjudged where another account owns it, as the node's own lays", () => {
		toolWrite(STEWARD, undefined, readme(STEWARD));
		const laid = plainWrite(STEWARD, readme(STEWARD, {}, "Draft only."));
		useOwnAccountForTests({ uid: (process.getuid?.() ?? 0) + 1, gid: 0 });

		expect(heldIn(pathOf(STEWARD), laid)).toEqual([]);
		expect(holds, "an unjudged part is no hold").toEqual([]);
	});

	it("is left unjudged where this machine's tool never wrote it", () => {
		heldIn(pathOf(STEWARD), plainWrite(STEWARD, readme(STEWARD)));
		const laid = plainWrite(LATER, readme(LATER, {}, "From elsewhere."));

		expect(heldIn(pathOf(LATER), laid)).toEqual([]);
	});
});

describe("the sums", () => {
	it("are kept in pi's state, which the agent fence holds read-only inside", () => {
		const home = join(records, "home");
		const state = process.env.XDG_STATE_HOME;
		const was = process.env.HOME;
		delete process.env.XDG_STATE_HOME;
		process.env.HOME = home;
		try {
			const kept = relative(home, vouchedFolder(records));

			expect(READ_ONLY).toContain(".local/state/pi");
			expect(kept).toMatch(/^\.local\/state\/pi\//);
		} finally {
			process.env.XDG_STATE_HOME = state;
			process.env.HOME = was;
		}
	});
});
