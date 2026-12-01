''
  bluetooth-links reads the kernel's lists of adapters and of the connections that are up, with
  who leads each, who started it and how it's secured, and each adapter's address and byte
  counts, writes each HCI command as the controller takes it and picks its answer out of the
  events, reads the signal, link quality, power, channel map and the adapter's version and maker
  from reply bytes, leaves a failed one null, keeps each link's last twenty reads and each
  adapter's traffic, asks the version once and then an idle adapter every thirty seconds, writes
  nothing new while nothing is connected, and replaces its file whole, readable by everyone; says
  an adapter that's up has stopped after three looks of answering nothing, not one down or gone,
  asks one stopped only every thirty seconds until it answers again, and reads what it sits on
  from sysfs
''
