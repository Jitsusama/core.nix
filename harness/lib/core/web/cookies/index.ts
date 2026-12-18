/**
 * Cookie module: Chrome cookie extraction, key management,
 * and puppeteer injection.
 */

export { holdsProfile } from "./extract.ts";
export { injectCookies } from "./inject.ts";
export {
	hasCachedKey,
	isSetUp,
	KeyringSetupNeeded,
	StaleKeyError,
	setupChromeKey,
} from "./setup.ts";
