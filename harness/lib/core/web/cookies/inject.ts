/**
 * Cookie injection: sets Chrome session cookies on a puppeteer
 * page before navigation. Bridges the cookie extraction and
 * browser domains.
 */

import type { Page } from "puppeteer-core";
import { getCookiesForUrl } from "./extract.ts";
import { KeyringSetupNeeded, StaleKeyError } from "./setup.ts";

/**
 * Inject the user's Chrome session cookies for a URL into a
 * puppeteer page. Best-effort: if cookies can't be read (no
 * Chrome profile, Keychain denied, etc.) we silently continue
 * without them. A key that is stale or not yet read from the keyring
 * is reported instead, since setup fixes it. A pi with no sealed
 * folder to copy Chrome's cookie file into reads none, so sets none
 * (`../sealed.ts`), unless it names one of its own, `into`. None is
 * set for a page this machine itself serves, whose server may take a
 * cookie as proof that the browser is the person's own
 * (`./this-machine.ts`).
 */
export async function injectCookies(
	page: Page,
	url: string,
	into?: string,
): Promise<void> {
	try {
		const cookies = await getCookiesForUrl(url, into);
		if (cookies.length) {
			await page.setCookie(...cookies);
		}
	} catch (err) {
		// Key errors need to propagate so the user gets guidance
		if (err instanceof StaleKeyError) throw err;
		if (err instanceof KeyringSetupNeeded) throw err;
		// Everything else gets a silent fallback because cookies are optional.
	}
}
