/**
 * A conversation a host opens on a role runs on the model its machine's
 * roles table names for that kind of work. A start hands a kind's role
 * on as the session's model (lib/mesh/sprout-kind.ts), and on a machine
 * whose sessions live in a shared host that start is an open naming
 * `role/find`, with no command line of the conversation's own: the
 * role is moved onto its model there as in a pi started alone
 * (extensions/model-roles-workflow/started.ts).
 *
 * The table's row names the scripted provider's second model, and the
 * seal's settings default to its first, so an answer from the second
 * is the table's doing. Runs on the host's pi, as support/host-pi.ts
 * finds it, skipped saying why without one.
 */

import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { ROLE_ENTRY } from "../../../extensions/model-roles-workflow/started.ts";
import { ROLE_PROVIDER } from "../../../lib/roles/index.ts";
import {
	type HostProcess,
	PI_ENGINE,
	startHost,
} from "./support/host-process.ts";
import {
	answeredLast,
	entriesOf,
	onHostPi,
	ROUND_TRIP_MS,
	untilAnswered,
} from "./support/hosted-case.ts";
import { harnessUnder } from "./support/quests.ts";
import { SCRIPTED_TOO, WHOAMI } from "./support/scripted-model.ts";
import { type Seal, seal } from "./support/seal.ts";

let sealed: Seal;
let host: HostProcess | undefined;
beforeEach(async () => {
	sealed = await seal();
	host = undefined;
});
afterEach(async () => {
	await host?.kill();
	await sealed.dispose();
});

/** What the host wrote, for a failure. */
function said(): string {
	return `The host wrote:\n${host?.errors()}`;
}

/** The model the table names for finding out, as a row writes it. */
const NAMED = `${SCRIPTED_TOO.provider}/${SCRIPTED_TOO.id}`;

/** Lay a roles table under the seal whose row for finding out names {@link NAMED}. */
async function tableNamesFind(): Promise<void> {
	const config = harnessUnder(sealed, "XDG_CONFIG_HOME");
	await mkdir(config, { recursive: true });
	await writeFile(
		join(config, "config.json"),
		JSON.stringify({
			version: 1,
			sections: { roles: { table: { find: [NAMED] } } },
		}),
	);
}

it(
	"a conversation opened on a role answers on the model its table names",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			await tableNamesFind();
			host = await startHost({
				seal: sealed,
				engine: PI_ENGINE,
				env: { PI_HOST_PACKAGE_DIR: pi },
			});
			const folder = join(sealed.home, "work");
			await mkdir(folder, { recursive: true });

			const opened = await host.open(folder, {
				model: { provider: ROLE_PROVIDER, id: "find" },
				first: WHOAMI,
			});
			await untilAnswered("the first words are answered", async () =>
				answeredLast(opened.file),
			);

			const entries = entriesOf(opened.file);
			expect(
				entries.find((entry) => entry.customType === ROLE_ENTRY)?.data,
				"the log keeps what the role was moved onto",
				// The scripted model reasons at no effort, which the entry says.
			).toMatchObject({ role: "find", model: `${NAMED}:off`, passed: [] });
			const answers = entries
				.map((entry) => entry.message)
				.filter(
					(message): message is Record<string, unknown> =>
						typeof message === "object" &&
						message !== null &&
						Reflect.get(message, "role") === "assistant",
				);
			expect(
				answers.map((message) => `${message.provider}/${message.model}`),
				"every answer came from the table's model",
			).toEqual(answers.map(() => NAMED));
			expect(answers.length, "it answered").toBeGreaterThan(0);
		});
	},
	ROUND_TRIP_MS,
);
