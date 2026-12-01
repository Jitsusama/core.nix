# Planted Quarantine Files

A folder laid out as the net's quarantine list is, a file for each test, which
the-quarantine-holds-one-test-a-file reads in place of the real one
(`../quarantine.nix`). `vm-a.json` holds its own test's entry and is passed
over; `vm-c.json` holds vm-a's, and must be named. This note, as the real
folder's is, is read as no test's file.
