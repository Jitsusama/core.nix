# What the Whole Repository Is Held To

The checks that read core as a repository rather than as a machine: its docs,
its folders, its names and its path patterns. Several are also given to other
repositories built on core, through `core.lib` in `lib-outputs.nix`.

| File                                        | Holds                                        |
| ------------------------------------------- | -------------------------------------------- |
| `docs-name-what-exists.{nix,sh}`            | each path a doc or description names exists  |
| `docs-name-what-exists-test.sh`             | that check refuses a made-up tree            |
| `every-folder-says-what-it-holds.{nix,sh}`  | each folder has a note saying what it holds  |
| `names.{nix,py}`                            | no name says a word the glossary replaces    |
| `names-kept.nix`                            | the names that check keeps, each with why    |
| `glossary.py`                               | the glossary gives each thing one word       |
| `said-words.{nix,py}`                       | each copy of a hypha's said words is equal   |
| `every-vm-test-keeps-to-the-pyramid.py`     | no VM test grows past twenty subtests        |
| `every-pattern-names-a-file.py`             | every tool's path pattern still names a file |
| `every-module-meets-the-others.sh`          | an example machine brings every module       |
| `every-hardware-address-is-made-up.sh`      | no hardware address is a real device's       |
| `every-hardware-address-is-made-up-test.sh` | that check refuses a copied address          |
| `stands-alone-waits.{nix,sh}`               | no file names more of what builds on core    |
| `stands-alone-waits-test.sh`                | that check refuses more, new and fewer       |
| `stands-alone-waiting/`                     | the files that still do, each with its count |
| `stands-alone-holds.{nix,sh}`               | no top folder says more names than its row   |
| `stands-alone-holds-test.sh`                | that check refuses more, and passes fewer    |
| `stands-alone-holds-waiting/`               | the folders that say them, each with its row |
| `stands-alone-holds-bare-waiting/`          | the folders that say the bare name, likewise |
| `stands-alone.{nix,sh}`                     | no file names what builds on core, but those |
| `stands-alone-refuses.sh`                   | a planted tree's every line was refused      |
| `stands-alone-dated.sh`                     | each file taken in naming it keeps to a row  |
| `stands-alone-dated-test.sh`                | that check refuses more, fewer and a late day |
| `stands-alone-dated-waiting/`               | those files, each with its lines and its day |
| `nothing-names-its-own-look.sh`             | nothing but the theme names a colour or face |
| `nothing-spells-a-mark.sh`                  | nothing but the theme spells a mark          |
| `the-desktop-speaks-its-javascript.sh`      | the shell calls no method its engine lacks   |
| `descriptions.nix`                          | reads and holds what each check proves       |
| `descriptions-planted/`                     | what that reader's check reads and plants    |
| `descriptions-beside/`                      | one read with the old table back beside it   |
| `checks.nix`                                | each of these, run on core itself            |

Many entries because each check keeps what it's made of under one name, side by
side: its Nix file, its script, the test that shows the script refusing and the
folder of what still waits on it, so the four are found and changed together,
and the table above is their index.

The checks that hold every file to a rule, with a shrinking list of the files
still waiting on it, live in `tests/rules/`.
