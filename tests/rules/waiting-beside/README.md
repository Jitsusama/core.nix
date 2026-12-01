# A Waiting List Come Back Beside Its Folder

`waiting-lists-hold-one-entry-a-file`, in `../waiting-checks.nix`, reads
`back-waiting/` as a rule's waiting folder, once with `back-waiting.nix`
beside it and once without. That file is the list as one file, as each list
was before its entries were a file each, so reading the folder with it beside
has to refuse it: nothing reads it, and an entry a rebase kept there is lost.
