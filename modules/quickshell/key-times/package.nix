# When keys were pressed (keytimes.cpp): a QML module built with the Qt
# Quickshell is built with, so the shell loads it in its own process and
# its launcher can time a key from the moment it was pressed to its frame.
{
  lib,
  stdenv,
  cmake,
  ninja,
  pkg-config,
  glib,
  qt6,
}:
stdenv.mkDerivation {
  pname = "quickshell-key-times";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./CMakeLists.txt
      ./keytimes.h
      ./keytimes.cpp
      ./keytimes_test.cpp
      ./walltimer.h
      ./walltimer.cpp
      ./walltimer_test.h
      ./walltimer_test.cpp
    ];
  };
  nativeBuildInputs = [
    cmake
    ninja
    pkg-config
  ];
  buildInputs = [
    glib
    qt6.qtbase
    qt6.qtdeclarative
  ];
  # A library, not a program, so there's nothing for Qt to wrap.
  dontWrapQtApps = true;
  # Its test sends keys through a Qt application with no screen.
  doCheck = true;
  preCheck = ''
    export QT_QPA_PLATFORM=offscreen
    export QT_PLUGIN_PATH=${qt6.qtbase}/${qt6.qtbase.qtPluginPrefix}
  '';
  # The test says how many of its bounds it judged and how many load left
  # untried, which ctest shows only for a test that fails unless it's
  # asked to show all, and a build that passes is cached, so its log is
  # the one place to see whether a run tried them.
  checkPhase = ''
    runHook preCheck
    ctest --verbose
    runHook postCheck
  '';
  cmakeFlags = [ (lib.cmakeFeature "QML_INSTALL_DIR" qt6.qtbase.qtQmlPrefix) ];
  meta = {
    description = "When each key was pressed, as a QML module, for the launcher's key timing";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
  };
}
