/**
 * A module whose load asks the process which folder it stands in, which
 * no module of the package may: every-extension.ts loads it beside the
 * extensions, so its count of such asks is seen to count one. The ask
 * is made by the module this one imports, since an extension's own ask
 * lies behind its imports too.
 */

export { stoodIn } from "./asks-the-folder-behind.ts";
