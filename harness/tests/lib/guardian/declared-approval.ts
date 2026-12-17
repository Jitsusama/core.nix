/**
 * A guard that asks an approval, declared as a case's gate needs it:
 * by its name alone, blocking where nothing says otherwise.
 */

import { declareGuard } from "../../../lib/guardian/policy.ts";

/** Declare `name` as a guard that asks the person an approval. */
export function declareApproval(name: string): void {
	declareGuard({
		name,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
}
