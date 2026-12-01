''
  a changed Linux builder guest's network is the one its option sets, 192.168.239.0/24 unless
  given another, handed to vmnet by its first address, the Mac's, through a vzvm patched to
  pass it on; a network that isn't private, has an octet past 255 or a host bit set is refused
  at build, one set on an unchanged guest is warned of, and a guest given nothing keeps its
  own; it pins the address handed, not what vmnet makes of it
''
