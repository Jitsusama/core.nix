# Where the disk-account daemon answers, under the account's runtime
# folder. It is written here once and read twice: by the daemon's unit,
# which listens there (home.nix), and by the disk's page's feed, which
# asks there (../local-sites/disk.nix), so the two can't part. Neither
# module imports the other for it: a machine with the daemon and no local
# sites, or the sites and no daemon, evaluates as it did.
"daemons/disk-account.sock"
