''
  what qt-compiles-qml-after-what-it-imports reads Qt's build graph by refuses a QML file
  compiled without waiting for a module it imports, whether the file names the module, a qmldir
  it follows does or a QML file of such a module does, never follows an optional import, passes
  a wait for the order alone and a thing that itself waits for the file, and refuses a graph in
  which it finds no module's type file, no step, a step of two files, a compiled file its own
  module's copy step doesn't name or an imported module nothing makes the type file of
''
