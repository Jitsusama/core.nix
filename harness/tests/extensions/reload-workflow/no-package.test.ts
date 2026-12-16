/**
 * A reload onto a tree where pi's settings name no package for the
 * harness, as on a cloud room, which hands pi the harness as a folder:
 * it is refused, and said for the room's node to count.
 */

import { expect, it } from "vitest";
import { PACKAGE_NAME } from "../../../extensions/reload-workflow/lifecycle.ts";
import { requestReload } from "../../../extensions/reload-workflow/transitions.ts";
import type { PackageSettings } from "../../../lib/internal/reload/settings.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import { useUnlikeSaid } from "../../support/unlike-said.ts";

const unlikeSaid = useUnlikeSaid();

/** Settings that name no package at all. */
const none: PackageSettings = {
	read: () => [],
	write: async () => {},
	rootOf: () => undefined,
};

it("refuses a tree, queues nothing, and says the refusal for its node to count", async () => {
	await expect(
		requestReload("try it", "/trees/a-tree", none, () => {}),
	).rejects.toThrow(
		`pi's settings name no package entry for ${PACKAGE_NAME}, so a reload cannot swap a tree in. Try the tree in a pi of its own, as a command: \`pi -p --no-session --no-extensions -e /trees/a-tree "<what to try>"\`.`,
	);

	expect(reloadSlot().request, "no reload is asked for").toBeUndefined();
	expect(unlikeSaid()).toEqual(["harness:reload"]);
});
