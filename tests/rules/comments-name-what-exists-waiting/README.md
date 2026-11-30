# Comments Waiting to Name What Exists

The comments naming a path gone, each as `file path` with how many times it's
named, waiting while its owner points it at where the thing is now. It is empty: a
change that moves a file fixes the comments naming it. The check fails on a
mention not listed, and on a line listed more often than it's found, so the
list only shrinks.

Each entry is a file of its own, named for the file and path it names, each
"/" as "+" and the space between as "@", holding how many times that comment
names it, as `tests/rules/waiting.nix` reads them, so two changes adding or
taking off different entries never meet in one file.

Many entries because each entry is a file of its own: were the list to grow
past 40, the folder grows with it rather than splitting by what each is for.
