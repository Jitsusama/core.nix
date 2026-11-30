# Assertions Waiting to Say What Was Wrong

The files holding assertions that can't show what each side held and say
nothing before every-assert-says-what-was-wrong, each with how many, waiting
while each gains a message or becomes a comparison the language shows. The
check fails on a file holding more, and on one holding fewer until its count
here is lowered, so the list only shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file. Many entries because each is a
file of its own, so a change touches only the entries it changes.
