/**
 * Model Roles Workflow extension.
 *
 * Registers each kind of work as a model, `role/find`, and moves a
 * session started on one onto the model this machine's roles table
 * names for it (started.ts). A session started on a plain model is
 * left alone. One started on a role other than building is moved up,
 * once, onto what building runs on, at a compaction whose summary
 * names its work as building (drift.ts).
 *
 * Registers `/model-roles`, which shows what each kind of work runs on
 * here, derives premium, primary and light per provider from the live
 * model registry, and names every model that a same-family,
 * cheaper-or-equal, newer sibling has made redundant (reading.ts).
 *
 * The derivation reads `ctx.modelRegistry` in process rather than pi's
 * settings file on disk, so it always answers for what is actually
 * installed and priced right now, not for a snapshot somebody wrote
 * down once.
 */

import type { ExtensionAPI, Theme } from "@earendil-works/pi-coding-agent";
import { view } from "../../lib/ui/panel.ts";
import { readModelRoles } from "./reading.ts";
import { renderRoles, renderWorkRoles } from "./render.ts";
import { registerWorkRoles } from "./started.ts";

export default function modelRolesWorkflow(pi: ExtensionAPI) {
	registerWorkRoles(pi);

	pi.registerCommand("model-roles", {
		description:
			"Show what each kind of work runs on here, premium, primary and light per provider, and which models an archaic audit found redundant.",
		handler: async (_args, ctx) => {
			const { work, warning, roles, archaic } = await readModelRoles(ctx);

			await view(ctx, {
				title: "Model Roles",
				content: (theme: Theme, _width: number) => [
					...renderWorkRoles(work, warning, theme),
					...renderRoles(roles, archaic, theme),
				],
			});
		},
	});
}
