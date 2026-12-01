''
  a window the shell shows standing still is asked for no update while two other windows'
  squares start moving ten times, one by a NumberAnimation and one by an XAnimator, through
  Qt's threaded render loop: Qt's lines name each window, and none asks the still one for an
  update after an animationStarted() its timer ran through, with nothing of the window's own
  since; Qt starts its timer over all three windows straight after animationStarted() in at
  least half of those starts, names the moving window's updates in every start, and the
  still window draws when its colour changes, judged by order alone
''
