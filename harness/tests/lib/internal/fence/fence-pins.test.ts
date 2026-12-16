/**
 * What a fenced command can move above what the fence closes, through
 * a real bubblewrap over a home folder of its own: neither pi's state
 * nor any folder above it, the host's record of each session's fence
 * among it, nor the folders holding quests' scratches, while the
 * folders beside them stay as writable as they were. It skips only
 * where no bubblewrap can make a namespace, as inside another sandbox.
 */

import { spawn, spawnSync } from "node:child_process";
import {
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { fenceArgs } from "../../../../lib/internal/fence/fence.ts";
import { pinnedAbove } from "../../../../lib/internal/fence/fence-pins.ts";
import { makeFoldersFirst } from "../../../../lib/internal/sandbox/sandbox.ts";
import { workingBwrap } from "./support/working-bwrap.ts";

const bwrap = workingBwrap();

/** Where the scripts a machine runs by a road's name lie, in a home folder. */
const ROADS = ".local/state/rooms";

/** Where the to-dos put before the person lie, in a home folder. */
const TO_DOS = ".local/state/mission/waiting";

/** Where the desktop shell keeps its own state, in a home folder. */
const SHELL = ".local/state/quickshell";

/** Where the person's portal keeps its state, in a home folder. */
const PORTAL = ".local/state/portal";

/** Where the agents daemon keeps its own records, in a home folder. */
const AGENTS = ".local/state/agents";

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

/** Where the desktop shell caches the code it compiled, in a home folder. */
const SHELL_CACHE = ".cache/quickshell";

/**
 * A command that takes the folder `at` away, by removing it or moving
 * it aside, and lays a link to `to` at its name. `ln` alone makes its
 * link inside a folder that stands, which says nothing of the name.
 */
const linkedOver = (at: string, to: string) =>
	`rm -rf ${at}; mv ${at} ${at}.aside; ln -sT ${to} ${at}`;

describe.skipIf(bwrap === undefined)(
	"what a fenced command can move above what the fence closes",
	() => {
		let home: string;
		let hosts: string;
		let scratches: string;
		let own: string;

		/** Whether `script` succeeds as a fenced command in `home`. */
		function fenced(script: string): boolean {
			const args = fenceArgs({
				home,
				runtimeDir: undefined,
				scratch: { root: scratches, own },
			});
			const ran = spawnSync(
				bwrap ?? "bwrap",
				["--unshare-user", ...args, "sh", "-c", script],
				{ encoding: "utf8" },
			);
			return ran.status === 0;
		}

		beforeAll(() => {
			home = realpathSync(mkdtempSync(join(tmpdir(), "fence-pins-")));
			hosts = join(home, ".local/state/pi/agentic-harness.pi/hosts");
			mkdirSync(hosts, { recursive: true });
			writeFileSync(join(hosts, "1-2.json"), "{}");
			mkdirSync(join(home, ".local/state/other"), { recursive: true });
			mkdirSync(join(home, ".local/share"), { recursive: true });
			scratches = join(home, ".cache/pi/agentic-harness.pi/quest-workspace");
			own = join(scratches, "QEST-20261119-AAAAAA");
			mkdirSync(own, { recursive: true });
			mkdirSync(join(home, ".cache/other"), { recursive: true });
			mkdirSync(join(home, TO_DOS), { recursive: true });
			writeFileSync(join(home, TO_DOS, "QEST-1.json"), "{}");
			mkdirSync(join(home, ROADS));
			writeFileSync(join(home, ROADS, "push-from-room"), "#!/bin/sh\n");
			mkdirSync(join(home, SHELL));
			writeFileSync(join(home, SHELL, "started-in-boot"), "one\n");
			mkdirSync(join(home, AGENTS));
			writeFileSync(join(home, AGENTS, "wants-kept.json"), "[]\n");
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
			mkdirSync(join(home, PORTAL, "history"), { recursive: true });
			writeFileSync(join(home, PORTAL, "last"), "one\n");
			writeFileSync(join(home, PORTAL, "history/home"), "a line typed\n");
			mkdirSync(join(home, SHELL_CACHE, "qmlcache"), { recursive: true });
			writeFileSync(join(home, SHELL_CACHE, "qmlcache/unit.qmlc"), "one\n");
			mkdirSync(join(home, ".local/state/mission/verdicts"));
			writeFileSync(
				join(home, ".local/state/mission/verdicts/verdicts.json"),
				"{}",
			);
		});

		afterAll(() => {
			rmSync(home, { recursive: true, force: true });
		});

		it("writes, renames and replaces nothing in the host's records", () => {
			const record = join(hosts, "1-2.json");
			expect(fenced(`echo x > ${record}`), "a record written").toBe(false);
			expect(fenced(`mv ${record} ${hosts}/3-4.json`), "renamed").toBe(false);
			expect(fenced(`mv ${hosts} ${home}/hosts`), "the folder moved").toBe(
				false,
			);
			expect(readFileSync(record, "utf8")).toBe("{}");
		});

		it("writes, removes and moves nothing of the desktop shell's state, and still reads it", () => {
			const shell = join(home, SHELL);
			const mark = join(shell, "started-in-boot");
			const state = join(home, ".local/state");

			expect(fenced(`echo two > ${mark}`), "the mark written").toBe(false);
			expect(fenced(`rm ${mark}`), "the mark removed").toBe(false);
			expect(fenced(`touch ${shell}/beside`), "a file made").toBe(false);
			expect(fenced(`mv ${shell} ${state}/moved`), "the folder moved").toBe(
				false,
			);
			expect(fenced(`cat ${mark}`), "the mark read").toBe(true);
			expect(readFileSync(mark, "utf8")).toBe("one\n");
		});

		it("lays, removes and moves nothing of what the agents daemon keeps beside itself, and still reads it", () => {
			const agents = join(home, AGENTS);
			const asks = join(agents, "wants-kept.json");
			const state = join(home, ".local/state");

			expect(fenced(`echo '[{}]' > ${asks}`), "its file of asks written").toBe(
				false,
			);
			expect(fenced(`rm ${asks}`), "its asks removed").toBe(false);
			expect(fenced(`touch ${agents}/landed.json`), "a file made").toBe(false);
			expect(fenced(`mv ${agents} ${state}/moved`), "the folder moved").toBe(
				false,
			);
			// Its own name: a link there would have every write of the
			// daemon's followed, and the home's whole state bound read-only.
			expect(fenced(`rm -r ${agents}`), "the folder removed").toBe(false);
			expect(
				fenced(linkedOver(agents, `${home}/.ssh`)),
				"a link laid in its place",
			).toBe(false);
			expect(lstatSync(agents).isDirectory(), "still a folder").toBe(true);
			expect(fenced(`cat ${asks}`), "its asks read").toBe(true);
			expect(readFileSync(asks, "utf8")).toBe("[]\n");
		});

		it("writes, replaces and moves nothing of what the pains' listener keeps, its routes among it, and still reads it", () => {
			const pains = join(home, PAINS);
			const routes = join(pains, "routes.json");
			const state = join(home, ".local/state");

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
			const state = join(home, ".local/state");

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
			const state = join(home, ".local/state");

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
			const state = join(home, ".local/state");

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

		it("writes, links, removes and moves nothing of the person's portal's state, and still reads it", () => {
			const portal = join(home, PORTAL);
			const place = join(portal, "last");
			const state = join(home, ".local/state");

			expect(fenced(`echo two >> ${place}`), "its place written").toBe(false);
			expect(fenced(`rm ${place}`), "its place removed").toBe(false);
			expect(
				fenced(`ln -s ${home}/.ssh/id ${portal}/laid`),
				"a link laid for it to write or read through",
			).toBe(false);
			expect(fenced(`mv ${portal} ${state}/moved`), "the folder moved").toBe(
				false,
			);
			// The folder's own name, which nothing but this entry closes.
			expect(fenced(`rm -r ${portal}`), "the folder removed").toBe(false);
			expect(
				fenced(linkedOver(portal, `${home}/.ssh`)),
				"a link laid in the folder's place",
			).toBe(false);
			expect(lstatSync(portal).isDirectory(), "still a folder").toBe(true);
			expect(fenced(`cat ${place}`), "its place read").toBe(true);
			expect(readFileSync(place, "utf8")).toBe("one\n");
			// What he typed at its line is emptied, and written by nothing.
			const typed = join(portal, "history");
			expect(fenced(`cat ${typed}/home`), "a line he typed read").toBe(false);
			expect(fenced(`test -z "$(ls -A ${typed})"`), "the folder empty").toBe(
				true,
			);
			expect(fenced(`echo x > ${typed}/home`), "a line laid there").toBe(false);
			expect(readFileSync(join(typed, "home"), "utf8")).toBe("a line typed\n");
		});

		// The case the folders are made first for: a command already
		// running as the portal first writes. A folder absent as a
		// command starts isn't emptied in it, so without the making the
		// command reads every word from then on.
		it("keeps what he seeks at the portal from a command begun before the portal first wrote it", async () => {
			const sought = join(home, PORTAL, "searches");
			const go = join(home, ".local/state/other/go");
			expect(existsSync(sought), "not there before a fence").toBe(false);

			makeFoldersFirst(home);
			const running = spawn(
				bwrap ?? "bwrap",
				[
					"--unshare-user",
					...fenceArgs({
						home,
						runtimeDir: undefined,
						scratch: { root: scratches, own },
					}),
					"sh",
					"-c",
					`i=0; until [ -e ${go} ] || [ $i -gt 400 ]; do i=$((i+1)); sleep 0.05; done; [ -e ${go} ] || exit 0; cat ${sought}/home`,
				],
				{ stdio: "ignore" },
			);
			const ended = new Promise<number | null>((resolve) => {
				running.on("close", resolve);
			});
			// As the portal does at his first search, outside every fence.
			mkdirSync(sought, { recursive: true });
			writeFileSync(join(sought, "home"), "a word sought\n");
			writeFileSync(go, "");

			expect(await ended, "what he sought read").not.toBe(0);
			expect(readFileSync(join(sought, "home"), "utf8")).toBe(
				"a word sought\n",
			);
		});

		it("writes, removes and moves nothing of the desktop shell's cache, still reads it, and still writes the caches beside it", () => {
			const cache = join(home, SHELL_CACHE);
			const unit = join(cache, "qmlcache/unit.qmlc");
			const caches = join(home, ".cache");

			expect(fenced(`echo two > ${unit}`), "a unit written").toBe(false);
			expect(fenced(`rm ${unit}`), "a unit removed").toBe(false);
			expect(fenced(`touch ${cache}/qmlcache/new.qmlc`), "a unit made").toBe(
				false,
			);
			expect(fenced(`mv ${cache} ${caches}/moved`), "the folder moved").toBe(
				false,
			);
			expect(fenced(`cat ${unit}`), "a unit read").toBe(true);
			expect(readFileSync(unit, "utf8")).toBe("one\n");
			expect(
				fenced(`touch ${caches}/other/thing`),
				"another program's cache written",
			).toBe(true);
		});

		it("writes, removes and moves none of the to-dos put before the person, and still reads them", () => {
			const waiting = join(home, TO_DOS);
			const item = join(waiting, "QEST-1.json");
			const mission = join(home, ".local/state/mission");

			expect(fenced(`echo x > ${item}`), "an item written").toBe(false);
			expect(fenced(`rm ${item}`), "an item removed").toBe(false);
			expect(fenced(`touch ${waiting}/QEST-2.json`), "an item made").toBe(
				false,
			);
			expect(fenced(`mv ${waiting} ${mission}/w2`), "the folder moved").toBe(
				false,
			);
			expect(fenced(`mv ${mission} ${mission}-moved`), "its holder moved").toBe(
				false,
			);
			expect(fenced(`cat ${item}`), "an item read").toBe(true);
			expect(readFileSync(item, "utf8")).toBe("{}");
			// An orchestrator writes what lies beside the folder by hand.
			expect(fenced(`touch ${mission}/top.json`), "a file beside it").toBe(
				true,
			);
		});

		it("writes, replaces and moves none of the desktop daemon's verdicts, and still reads them", () => {
			const mission = join(home, ".local/state/mission");
			const kept = join(mission, "verdicts/verdicts.json");

			expect(fenced(`echo x > ${kept}`), "written").toBe(false);
			// Written beside the folder, where a fenced command may write.
			expect(
				fenced(`echo x > ${mission}/new && mv ${mission}/new ${kept}`),
				"replaced whole, as the daemon writes it",
			).toBe(false);
			expect(fenced(`rm ${kept}`), "removed").toBe(false);
			expect(fenced(`touch ${mission}/verdicts/more`), "added to").toBe(false);
			expect(fenced(`mv ${mission}/verdicts ${mission}/v2`), "moved").toBe(
				false,
			);
			expect(fenced(`cat ${kept}`), "read").toBe(true);
			expect(readFileSync(kept, "utf8")).toBe("{}");
		});

		it("writes, replaces and moves none of the scripts a road runs, and still reads them", () => {
			const state = join(home, ".local/state");
			const roads = join(home, ROADS);
			const script = join(roads, "push-from-room");

			expect(fenced(`echo x >> ${script}`), "written").toBe(false);
			// Written beside the folder, where a fenced command may write.
			expect(
				fenced(
					`echo x > ${state}/other/new && mv ${state}/other/new ${script}`,
				),
				"replaced whole",
			).toBe(false);
			expect(fenced(`rm ${script}`), "removed").toBe(false);
			expect(fenced(`touch ${roads}/another`), "added to").toBe(false);
			expect(fenced(`mv ${roads} ${state}/roads-moved`), "moved").toBe(false);
			// The move that would put another folder in its place.
			expect(fenced(`mv ${state} ${state}-moved`), "its holder moved").toBe(
				false,
			);
			expect(fenced(`cat ${script}`), "read").toBe(true);
			expect(readFileSync(script, "utf8")).toBe("#!/bin/sh\n");
		});

		it("moves no folder above pi's state, so none stands in its place", () => {
			for (const folder of [".local/state", ".local"]) {
				expect(
					fenced(`mv ${home}/${folder} ${home}/${folder}-moved`),
					`${folder} moved`,
				).toBe(false);
				expect(existsSync(join(home, folder)), `${folder} is gone`).toBe(true);
			}
			expect(
				existsSync(join(hosts, "1-2.json")),
				"the host's record is gone",
			).toBe(true);
		});

		it("moves no folder above quests' scratches", () => {
			for (const folder of [
				".cache",
				".cache/pi",
				".cache/pi/agentic-harness.pi",
			]) {
				expect(
					fenced(`mv ${home}/${folder} ${home}/${folder}-moved`),
					`${folder} moved`,
				).toBe(false);
			}
			expect(existsSync(own), "the quest's own scratch is gone").toBe(true);
		});

		it("still writes beside them as before", () => {
			expect(
				fenced(
					`touch ${home}/.local/state/other/f && mkdir ${home}/.local/state/new && mv ${home}/.local/state/new ${home}/.local/state/newer && touch ${own}/f && touch ${home}/.cache/other/f && mkdir ${home}/.cache/pi/made`,
				),
				"a write beside the pinned folders was refused",
			).toBe(true);
			expect(
				existsSync(join(home, ".local/state/newer")),
				"the folder made and renamed beside them is gone",
			).toBe(true);
		});

		// Its records lie past the link, so they name no fence (session-host).
		it("leaves a home whose state is a link as writable as it was", () => {
			const linked = realpathSync(
				mkdtempSync(join(tmpdir(), "fence-pins-link-")),
			);
			try {
				const place = join(linked, "home");
				const elsewhere = join(linked, "state");
				mkdirSync(join(place, ".local/share"), { recursive: true });
				mkdirSync(join(elsewhere, "pi"), { recursive: true });
				symlinkSync(elsewhere, join(place, ".local/state"));
				const args = fenceArgs({ home: place, runtimeDir: undefined });
				const ran = spawnSync(
					bwrap ?? "bwrap",
					[
						"--unshare-user",
						...args,
						"sh",
						"-c",
						`touch ${place}/.local/share/f && mkdir ${place}/.local/lib`,
					],
					{ encoding: "utf8" },
				);
				expect(ran.status, ran.stderr).toBe(0);
				expect(
					existsSync(join(place, ".local/lib")),
					"no folder was made in .local",
				).toBe(true);
			} finally {
				rmSync(linked, { recursive: true, force: true });
			}
		});
	},
);

describe("where the fence pins a folder", () => {
	const folders = new Set(["/h/.a", "/h/.a/b", "/h/.a/b/c"]);
	const disk = {
		kind: (path: string) =>
			folders.has(path) ? ("folder" as const) : undefined,
		entries: () => [],
	};

	it("pins each folder above a closed path, after its holder and before what lies in it", () => {
		expect(
			pinnedAbove(
				[
					"--ro-bind",
					"/h",
					"/h",
					"--bind",
					"/h/.a",
					"/h/.a",
					"--ro-bind",
					"/h/.a/b/c",
					"/h/.a/b/c",
				],
				"/h",
				disk,
			),
		).toEqual([
			"--ro-bind",
			"/h",
			"/h",
			"--bind",
			"/h/.a",
			"/h/.a",
			"--bind",
			"/h/.a/b",
			"/h/.a/b",
			"--ro-bind",
			"/h/.a/b/c",
			"/h/.a/b/c",
		]);
	});

	it("pins each folder above a named home outside the home folder, up to the disk's top", () => {
		const named = {
			kind: (path: string) =>
				["/w", "/w/runs", "/w/runs/a"].includes(path)
					? ("folder" as const)
					: undefined,
			entries: () => [],
		};
		expect(
			pinnedAbove(
				["--bind", "/", "/", "--ro-bind", "/w/runs/a", "/w/runs/a"],
				"/h",
				named,
				["/w/runs/a"],
			),
		).toEqual([
			"--bind",
			"/",
			"/",
			"--bind",
			"/w",
			"/w",
			"--bind",
			"/w/runs",
			"/w/runs",
			"--ro-bind",
			"/w/runs/a",
			"/w/runs/a",
		]);
		expect(
			pinnedAbove(
				["--bind", "/", "/", "--ro-bind", "/w/runs/a", "/w/runs/a"],
				"/h",
				named,
			),
			"a folder outside the home folder no setting names is left as it was",
		).toEqual(["--bind", "/", "/", "--ro-bind", "/w/runs/a", "/w/runs/a"]);
	});

	it("pins before the --perms a mount takes, never between them", () => {
		expect(
			pinnedAbove(
				["--bind", "/h", "/h", "--perms", "0700", "--tmpfs", "/h/.a/b"],
				"/h",
				disk,
			),
		).toEqual([
			"--bind",
			"/h",
			"/h",
			"--bind",
			"/h/.a",
			"/h/.a",
			"--perms",
			"0700",
			"--tmpfs",
			"/h/.a/b",
		]);
	});

	it("pins nothing inside a read-only folder, where nothing moves", () => {
		const args = [
			"--ro-bind",
			"/h",
			"/h",
			"--ro-bind",
			"/h/.a/b/c",
			"/h/.a/b/c",
		];
		expect(pinnedAbove(args, "/h", disk)).toEqual(args);
	});

	it("pins the shallower of two folders first where both go in one place", () => {
		expect(
			pinnedAbove(
				["--bind", "/h", "/h", "--ro-bind", "/h/.a/b/c", "/h/.a/b/c"],
				"/h",
				disk,
			),
		).toEqual([
			"--bind",
			"/h",
			"/h",
			"--bind",
			"/h/.a",
			"/h/.a",
			"--bind",
			"/h/.a/b",
			"/h/.a/b",
			"--ro-bind",
			"/h/.a/b/c",
			"/h/.a/b/c",
		]);
	});

	it("pins a folder before the first mount within it laid after its holder, covering none", () => {
		const within = {
			kind: (path: string) =>
				["/h/.a", "/h/.a/b", "/h/.a/x"].includes(path)
					? ("folder" as const)
					: undefined,
			entries: () => [],
		};
		expect(
			pinnedAbove(
				[
					"--bind",
					"/h",
					"/h",
					"--bind",
					"/h/.a/x",
					"/h/.a/x",
					"--ro-bind",
					"/h/.a/b/c",
					"/h/.a/b/c",
				],
				"/h",
				within,
			),
		).toEqual([
			"--bind",
			"/h",
			"/h",
			"--bind",
			"/h/.a",
			"/h/.a",
			"--bind",
			"/h/.a/x",
			"/h/.a/x",
			"--bind",
			"/h/.a/b",
			"/h/.a/b",
			"--ro-bind",
			"/h/.a/b/c",
			"/h/.a/b/c",
		]);
	});

	it("never binds a link, only the folders around it", () => {
		// /h/.l/s is a link: bubblewrap would bind where it leads.
		const kinds: Record<string, "folder" | "file" | "link"> = {
			"/h/.l": "folder",
			"/h/.l/s": "link",
		};
		const linked = {
			kind: (path: string) => kinds[path],
			entries: () => [],
		};
		expect(
			pinnedAbove(
				[
					"--bind",
					"/h",
					"/h",
					"--ro-bind",
					"/h/.l/s/x",
					"/h/.l/s/x",
					"--ro-bind",
					"/h/.l/s/y",
					"/h/.l/s/y",
				],
				"/h",
				linked,
			),
		).toEqual([
			"--bind",
			"/h",
			"/h",
			"--bind",
			"/h/.l",
			"/h/.l",
			"--ro-bind",
			"/h/.l/s/x",
			"/h/.l/s/x",
			"--ro-bind",
			"/h/.l/s/y",
			"/h/.l/s/y",
		]);
	});

	it("pins above an overlay before its source, never between the two", () => {
		expect(
			pinnedAbove(
				[
					"--bind",
					"/h",
					"/h",
					"--overlay-src",
					"/h/.a/b/c",
					"--tmp-overlay",
					"/h/.a/b/c",
				],
				"/h",
				disk,
			),
		).toEqual([
			"--bind",
			"/h",
			"/h",
			"--bind",
			"/h/.a",
			"/h/.a",
			"--bind",
			"/h/.a/b",
			"/h/.a/b",
			"--overlay-src",
			"/h/.a/b/c",
			"--tmp-overlay",
			"/h/.a/b/c",
		]);
	});

	it("refuses an option it can't read past, rather than leave a folder movable", () => {
		expect(() => pinnedAbove(["--overlay", "/h"], "/h", disk)).toThrow(
			/can't pin past bubblewrap's --overlay/,
		);
	});
});
