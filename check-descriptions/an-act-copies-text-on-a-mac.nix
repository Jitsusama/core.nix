''
  A Mac's build of copy-text feeds the clipboard tool it names the text on its standard input
  byte for byte, told the letters are UTF-8, with no environment and no niri to find, and keeps
  it in no file; it refuses a word, no text and text holding a NUL byte before the tool is
  started; and where the tool fails it says so and ends 69. The tool is a stand-in for macOS'
  own, so the build checked is one for Linux.
''
