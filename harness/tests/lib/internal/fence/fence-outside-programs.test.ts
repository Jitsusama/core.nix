/**
 * What a fenced command can do to the state four programs keep under
 * the home folder and act on from outside every fence, through a real
 * bubblewrap over a home folder of its own: the pains' listener's
 * folder, the marks the readers of outside sources keep, the clone of
 * core the delivery watch fetches, and the to-do daemon's folder. It
 * writes, replaces, moves and links nothing of them, still reads them,
 * and still rewrites the watch's ledger beside its clone. It skips only
 * where no bubblewrap can make a namespace, as inside another sandbox.
 */

import {
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { linkedOver, ranFenced } from "./support/fenced-home.ts";
import { workingBwrap } from "./support/working-bwrap.ts";

const bwrap = workingBwrap();

/** Where the listener for what hurt the person keeps its state, in a home folder. */
const PAINS = ".local/state/pain-points";

/** Where the readers of outside sources keep their marks, in a home folder. */
const READERS = ".local/state/sense-reader";

/** Where the delivery watch keeps its state, in a home folder. */
const WATCH = ".local/state/cadence";

/** The clone of core the delivery watch keeps fetched, in a home folder. */
const CLONE = `${WATCH}/core.git`;

/** Where the to-do daemon keeps a clone of core of its own, in a home folder. */
const TO_DO = ".local/state/to-do";

describe.skipIf(bwrap === undefined)(
	"what a fenced command can do to what programs outside every fence keep",
	() => {
		let home: string;
		let state: string;

		/** Whether `script` succeeds as a fenced command in `home`. */
		const fenced = (script: string): boolean =>
			ranFenced(bwrap, { home, runtimeDir: undefined }, script);

		beforeAll(() => {
			home = realpathSync(mkdtempSync(join(tmpdir(), "fence-outside-")));
			state = join(home, ".local/state");
			mkdirSync(join(state, "other"), { recursive: true });
			mkdirSync(join(home, PAINS));
			writeFileSync(join(home, PAINS, "routes.json"), "{}\n");
			mkdirSync(join(home, READERS, "changes/hosts/one"), { recursive: true });
			writeFileSync(join(home, READERS, "changes/read-at.json"), "{}\n");
			writeFileSync(join(home, READERS, "changes/hosts/one/seen"), "one\n");
			mkdirSync(join(home, CLONE), { recursive: true });
			writeFileSync(join(home, CLONE, "config"), "[core]\n");
			writeFileSync(join(home, WATCH, "findings.jsonl"), "{}\n");
			mkdirSync(join(home, TO_DO, "core.git"), { recursive: true });
			writeFileSync(join(home, TO_DO, "core.git/config"), "[core]\n");
		});

		afterAll(() => {
			rmSync(home, { recursive: true, force: true });
		});

		it("writes, replaces and moves nothing of what the pains' listener keeps, its routes among it, and still reads it", () => {
			const pains = join(home, PAINS);
			const routes = join(pains, "routes.json");

			expect(
				fenced(`echo '{"fallback":"OTHER1"}' > ${routes}`),
				"its routes written",
			).toBe(false);
			// Written beside the folder, where a fenced command may write.
			expect(
				fenced(
					`echo x > ${state}/other/new && mv ${state}/other/new ${routes}`,
				),
				"its routes replaced whole",
			).toBe(false);
			expect(fenced(`rm ${routes}`), "its routes removed").toBe(false);
			expect(fenced(`touch ${pains}/aside.jsonl`), "a file made").toBe(false);
			expect(fenced(`mv ${pains} ${state}/moved`), "the folder moved").toBe(
				false,
			);
			// Its own name: a link there would have both units write through it.
			expect(fenced(`rm -r ${pains}`), "the folder removed").toBe(false);
			expect(
				fenced(linkedOver(pains, `${home}/.ssh`)),
				"a link laid in its place",
			).toBe(false);
			expect(lstatSync(pains).isDirectory(), "still a folder").toBe(true);
			expect(fenced(`cat ${routes}`), "its routes read").toBe(true);
			expect(readFileSync(routes, "utf8")).toBe("{}\n");
		});

		it("writes, replaces and moves none of the marks the readers of outside sources keep, and still reads them", () => {
			const readers = join(home, READERS);
			const read = join(readers, "changes/read-at.json");
			const seen = join(readers, "changes/hosts/one/seen");

			expect(fenced(`echo '{"one":9}' > ${read}`), "a time written").toBe(
				false,
			);
			// As the reader keeps each: a file beside it, renamed over it.
			expect(
				fenced(`echo x > ${read}.new && mv ${read}.new ${read}`),
				"a time replaced whole, from beside it",
			).toBe(false);
			expect(
				fenced(`echo x > ${state}/other/new && mv ${state}/other/new ${read}`),
				"a time replaced whole, from outside the folder",
			).toBe(false);
			expect(fenced(`echo two > ${seen}`), "a host's mark written").toBe(false);
			expect(fenced(`rm ${seen}`), "a host's mark removed").toBe(false);
			expect(fenced(`mkdir ${readers}/mail`), "a source's folder made").toBe(
				false,
			);
			expect(
				fenced(`mv ${readers}/changes ${readers}/aside`),
				"a source's folder moved",
			).toBe(false);
			expect(fenced(`mv ${readers} ${state}/moved`), "the folder moved").toBe(
				false,
			);
			expect(
				fenced(linkedOver(readers, `${home}/.ssh`)),
				"a link laid in its place",
			).toBe(false);
			expect(lstatSync(readers).isDirectory(), "still a folder").toBe(true);
			expect(fenced(`cat ${read} ${seen}`), "the marks read").toBe(true);
			expect(readFileSync(read, "utf8")).toBe("{}\n");
			expect(readFileSync(seen, "utf8")).toBe("one\n");
		});

		it("lays, replaces and moves nothing in the clone the delivery watch keeps, nor the clone itself, and still writes the ledger beside it", () => {
			const watch = join(home, WATCH);
			const clone = join(home, CLONE);
			const config = join(clone, "config");
			const ledger = join(watch, "findings.jsonl");

			expect(
				fenced(`printf '[core]\\n\\tfsmonitor = /x\\n' > ${config}`),
				"its settings written",
			).toBe(false);
			// Written beside the clone, where a fenced command may write.
			expect(
				fenced(`echo x > ${watch}/new && mv ${watch}/new ${config}`),
				"its settings replaced whole",
			).toBe(false);
			expect(fenced(`rm ${config}`), "its settings removed").toBe(false);
			expect(fenced(`mkdir ${clone}/hooks`), "a hooks folder made").toBe(false);
			expect(
				fenced(`ln -s ${home}/src ${clone}/commondir`),
				"a link laid in it",
			).toBe(false);
			// The two ways round an entry for the clone alone: the clone
			// moved aside for another, and the folder holding it moved.
			expect(fenced(`mv ${clone} ${watch}/aside.git`), "the clone moved").toBe(
				false,
			);
			expect(fenced(`rm -r ${clone}`), "the clone removed").toBe(false);
			expect(
				fenced(linkedOver(clone, `${home}/src`)),
				"a link laid in the clone's place",
			).toBe(false);
			expect(fenced(`mv ${watch} ${state}/moved`), "its holder moved").toBe(
				false,
			);
			expect(lstatSync(clone).isDirectory(), "still a folder").toBe(true);
			expect(fenced(`cat ${config}`), "its settings read").toBe(true);
			expect(readFileSync(config, "utf8")).toBe("[core]\n");
			// What a session's own word of a fix rewrites, as the watch keeps
			// it: a file beside the ledger, renamed over it.
			expect(
				fenced(`echo '{"k":1}' > ${ledger}.new && mv ${ledger}.new ${ledger}`),
				"the ledger beside the clone kept whole",
			).toBe(true);
			expect(readFileSync(ledger, "utf8")).toBe('{"k":1}\n');
		});

		it("lays, replaces and moves nothing of the to-do daemon's own clone, nor a clone in its place", () => {
			const folder = join(home, TO_DO);
			const clone = join(folder, "core.git");
			const config = join(clone, "config");

			expect(
				fenced(`printf '[core]\\n\\thooksPath = /x\\n' > ${config}`),
				"its settings written",
			).toBe(false);
			// Written beside the folder, where a fenced command may write.
			expect(
				fenced(
					`echo x > ${state}/other/new && mv ${state}/other/new ${config}`,
				),
				"its settings replaced whole",
			).toBe(false);
			expect(fenced(`mkdir ${clone}/hooks`), "a hooks folder made").toBe(false);
			// The daemon clones only where no folder stands, so a clone a
			// command put in its place would be the one it reads.
			expect(fenced(`mv ${clone} ${folder}/aside.git`), "the clone moved").toBe(
				false,
			);
			expect(fenced(`rm -r ${clone}`), "the clone removed").toBe(false);
			expect(fenced(`mkdir ${folder}/other.git`), "another laid").toBe(false);
			expect(fenced(`mv ${folder} ${state}/moved`), "the folder moved").toBe(
				false,
			);
			expect(
				fenced(linkedOver(folder, `${home}/src`)),
				"a link laid in the folder's place",
			).toBe(false);
			expect(lstatSync(folder).isDirectory(), "still a folder").toBe(true);
			expect(fenced(`cat ${config}`), "its settings read").toBe(true);
			expect(readFileSync(config, "utf8")).toBe("[core]\n");
		});
	},
);
