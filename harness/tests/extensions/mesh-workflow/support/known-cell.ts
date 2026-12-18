/**
 * What the tests of a send to an address no presence holds share: a
 * hypha's record in the fixture's folder, which makes its tag a
 * cell's, and a live cell on a hypha.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import { fixture } from "./mesh.ts";

/** The hypha an address is the tag of, as its record lies in the folder. */
export function hypha(
	id: string,
	over: {
		status?: string;
		machine?: string;
		title?: string;
		asker?: string;
	} = {},
) {
	const sessions =
		over.machine === undefined
			? []
			: [
					"sessions:",
					"  - id: 01a240a3-81ec-77c3-9fe3-870ec8cb498c",
					"    started: 2026-12-17T09:00:00.000Z",
					"    status: detached",
					"    process:",
					`      hostId: ${over.machine}`,
					"      pid: 2",
					"      startToken: Thu Dec 17 09:00:00 2026",
				];
	mkdirSync(join(fixture.paths.quests, id), { recursive: true });
	writeFileSync(
		join(fixture.paths.quests, id, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			`status: ${over.status ?? "active"}`,
			"priority: active",
			"rank: 1",
			"started: 2026-12-17",
			"updated: 2026-12-17",
			...sessions,
			...(over.asker === undefined ? [] : [`asker: ${over.asker}`]),
			"---",
			`# ${over.title ?? "Count the Sends Refused"}`,
			"",
		].join("\n"),
	);
}

/** A live cell on a hypha, as its presence says it. */
export function cellOn(quest: string, address: string) {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: `session-${address}`,
		addresses: [address],
		groups: [],
		quest,
		worksOn: "",
		owns: [],
		busy: false,
		at: new Date().toISOString(),
	});
}
