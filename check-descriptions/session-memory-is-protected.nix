''
  session.slice and app.slice carry hard memory floors and agents.slice a soft one, and every
  slice above them carries one hard and one soft floor, the same at each; session.slice,
  app.slice and agents.slice keep what they swap out compressed in memory, never writing it to
  disk; and neither agents.slice nor any slice above it holds that compressed pool to a ceiling
  but infinity, which the check is seen refusing at 1G and 0 and taking at infinity
''
