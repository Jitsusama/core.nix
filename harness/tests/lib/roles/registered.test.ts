/**
 * Whether this process's pi holds the roles as models, which whoever
 * starts a pi beside it on a role goes by: a pi that holds none ends
 * at once on one.
 */

import { afterEach, describe, expect, it } from "vitest";
import { registerWorkRoles } from "../../../extensions/model-roles-workflow/started.ts";
import { rolesHeld, rolesRegistered } from "../../../lib/roles/index.ts";
import { fakePi } from "../../support/fake-pi.ts";

afterEach(() => rolesRegistered(false));

describe("whether this pi holds the roles as models", () => {
	it("is no until they are registered, and no again once that is taken back", () => {
		expect(rolesHeld(), "before").toBe(false);

		rolesRegistered();
		expect(rolesHeld(), "once registered").toBe(true);

		rolesRegistered(false);
		expect(rolesHeld(), "taken back").toBe(false);
	});

	it("is yes once the extension has given pi every role", () => {
		registerWorkRoles(fakePi({ registerVirtualModel: (() => {}) as never }));

		expect(rolesHeld()).toBe(true);
	});

	it("is no on a pi from before virtual models, whatever an earlier load said", () => {
		rolesRegistered();

		registerWorkRoles(fakePi({ registerVirtualModel: undefined as never }));

		expect(rolesHeld()).toBe(false);
	});
});
