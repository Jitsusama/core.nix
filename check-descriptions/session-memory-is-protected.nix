''
  session.slice and app.slice carry hard memory floors and agents.slice a soft one, and every
  slice above them carries one hard and one soft floor, the same at each; session.slice,
  app.slice and agents.slice keep what they swap out compressed in memory, never writing it to
  disk, and agents.slice sets no ceiling on its share of that compressed pool
''
