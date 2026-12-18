# What each of the shell's files that the checks copy imports of the
# shell's own, by its path under modules/quickshell. helpers.nix's copied
# brings these with each file a check names, and a file whose imports differ
# from its row here fails every check copying it, so a new import goes here
# in the same change. A file importing nothing of the shell's has no row.
{
  "Choice.qml" = [
    "Columns.js"
    "Measures.js"
    "Reading.js"
  ];
  "CommandBinding.js" = [
    "Commands.js"
    "Ex.js"
    "Operators.js"
  ];
  "CommandLine.qml" = [
    "Bands.js"
    "Commands.js"
    "LineEditing.js"
  ];
  "Commands.js" = [ "Ex.js" ];
  "ConnectedKeyboards.qml" = [ "launcher/Keyboards.js" ];
  "Copied.qml" = [ "Copied.js" ];
  "CopySign.js" = [
    "SessionLines.js"
    "Viewers.js"
    "launcher/Numbers.js"
    "launcher/TalkTo.js"
  ];
  "CopySign.qml" = [
    "CopySign.js"
    "launcher/Shared.js"
  ];
  "Crumbs.js" = [ "Reading.js" ];
  "Daemon.qml" = [
    "Hearing.js"
    "Mending.js"
    "Tries.js"
  ];
  "Devices.js" = [ "Crossing.js" ];
  "Drafts.qml" = [
    "Kept.js"
    "launcher/Drafts.js"
    "launcher/TalkSentOn.js"
  ];
  "DrawerPage.js" = [ "Search.js" ];
  "DrawerValue.js" = [
    "Identifier.js"
    "Reading.js"
  ];
  "Editing.js" = [ "Typing.js" ];
  "FileFacts.js" = [ "When.js" ];
  "Files.qml" = [ "FileFacts.js" ];
  "Finding.js" = [ "LineEditing.js" ];
  "ForYouHolds.qml" = [
    "Hearing.js"
    "launcher/ForYouAsks.js"
    "launcher/ForYouCells.js"
    "launcher/LookWants.js"
    "pieces/Holding.js"
  ];
  "CallHeard.qml" = [ "NoticeLine.js" ];
  "HeardOf.js" = [ "Viewers.js" ];
  "HeldListing.js" = [ "SessionStarts.js" ];
  "KeyActs.js" = [ "QueryKeys.js" ];
  "KeyboardLayout.qml" = [ "launcher/Keyboards.js" ];
  "Knocks.qml" = [
    "Knock.js"
    "SessionLines.js"
  ];
  "Mark.qml" = [ "MarkSize.js" ];
  "ModeMarks.js" = [ "QueryKeys.js" ];
  "Niri.qml" = [ "NiriRecords.js" ];
  "NoiseCancelling.qml" = [ "launcher/ByEar.js" ];
  "NoticeLine.qml" = [
    "Asks.js"
    "NoticeLine.js"
  ];
  "NoticeRow.qml" = [ "Columns.js" ];
  "Pasting.qml" = [ "Pasting.js" ];
  "PiSource.qml" = [ "PiSource.js" ];
  "Picks.qml" = [
    "launcher/Fading.js"
    "launcher/Rank.js"
  ];
  "PixelCells.qml" = [ "Pixels.js" ];
  "PixelMark.qml" = [ "Pixels.js" ];
  "Polkit.js" = [ "QuestId.js" ];
  "PolkitCard.qml" = [ "Polkit.js" ];
  "Prompt.qml" = [
    "Bands.js"
    "Confirm.js"
    "Crumbs.js"
    "Editing.js"
    "KeyActs.js"
    "KeyNames.js"
    "MarkSize.js"
    "Measures.js"
    "Operators.js"
    "QueryKeys.js"
    "Reading.js"
    "Typing.js"
  ];
  "PromptFoot.qml" = [ "Bands.js" ];
  "PromptHead.qml" = [ "Bands.js" ];
  "QueryKeys.js" = [
    "Finding.js"
    "Operators.js"
  ];
  "ReadsOn.qml" = [
    "Measures.js"
    "Reading.js"
  ];
  "Rehearsals.js" = [
    "SessionLines.js"
    "Viewers.js"
  ];
  "Reopening.js" = [ "Places.js" ];
  "Rides.js" = [ "Waiting.js" ];
  "ScreenPicture.qml" = [ "Wallpaper.js" ];
  "Sessions.qml" = [
    "GivingBack.js"
    "HeardOf.js"
    "Hearing.js"
    "HeldListing.js"
    "Kept.js"
    "Ostioles.js"
    "PiSource.js"
    "Places.js"
    "Rehearsals.js"
    "Reopening.js"
    "Rides.js"
    "SessionLines.js"
    "SessionReturns.js"
    "SessionStarts.js"
    "SessionWindows.js"
    "StartHolder.js"
    "StartRealm.js"
    "Viewers.js"
    "Waiting.js"
    "WantMoves.js"
    "WantRaisings.js"
    "WantTurns.js"
    "WantsCleared.js"
    "WantsLeft.js"
    "WantsSaved.js"
    "launcher/Order.js"
    "launcher/Shows.js"
  ];
  "SessionLines.js" = [ "Viewers.js" ];
  "SessionTalks.js" = [
    "TalkLine.js"
    "Told.js"
  ];
  "SetWords.js" = [
    "Commands.js"
    "launcher/ActsSaid.js"
  ];
  "SpendWatch.qml" = [ "SpendWatch.js" ];
  "StatusLine.qml" = [ "Bands.js" ];
  "TalkAsks.js" = [ "TalkPuts.js" ];
  "TalkColon.js" = [
    "TalkPuts.js"
    "TalkStarts.js"
    "TalkWhere.js"
  ];
  "TalkLine.js" = [
    "TalkHeld.js"
    "TalkNotes.js"
    "Told.js"
  ];
  "TalkOver.js" = [ "launcher/Sprouting.js" ];
  "TalkStarts.js" = [
    "TalkAsks.js"
    "TalkPuts.js"
    "launcher/Sprouting.js"
  ];
  "TalkThread.js" = [
    "TalkHeld.js"
    "TalkLine.js"
  ];
  "TalkVoid.js" = [ "TalkLine.js" ];
  "TalkThread.qml" = [ "TalkThread.js" ];
  "Taken.qml" = [ "Fuzzy.js" ];
  "Trials.qml" = [
    "launcher/DrawerSaid.js"
    "launcher/Presented.js"
    "launcher/Stepped.js"
    "launcher/Thread.js"
    "launcher/Trials.js"
  ];
  "Viewers.js" = [ "Reopening.js" ];
  "Waiting.js" = [
    "PiSource.js"
    "QuestId.js"
    "WaitingCleared.js"
    "WaitingWord.js"
  ];
  "WaitingAfar.js" = [
    "Waiting.js"
    "WaitingCleared.js"
    "WaitingWord.js"
  ];
  "WaitingAfarBack.js" = [ "WaitingAfar.js" ];
  "WaitingAsked.js" = [ "WaitingWord.js" ];
  "WaitingCleared.js" = [ "WaitingWord.js" ];
  "WaitingRises.js" = [
    "Waiting.js"
    "WaitingAfar.js"
    "WaitingAsked.js"
    "WaitingWord.js"
  ];
  "WaitingWord.js" = [ "WaitingTurned.js" ];
  "WantMoves.js" = [
    "SessionLines.js"
    "Viewers.js"
    "WantRaisings.js"
  ];
  "WantTurns.js" = [
    "SessionLines.js"
    "Viewers.js"
    "WantRaisings.js"
  ];
  "WantsCleared.js" = [ "WantsSaved.js" ];
  "WantsLeft.js" = [
    "WantSums.js"
    "WantsCleared.js"
    "WantsSaved.js"
  ];
  "launcher/Accessories.qml" = [
    "Devices.js"
    "Fuzzy.js"
    "launcher/Links.js"
    "launcher/Nearby.js"
    "launcher/Order.js"
  ];
  "launcher/ActsSaid.js" = [
    "launcher/KeysSaid.js"
    "launcher/Presented.js"
  ];
  "launcher/AgentsFold.qml" = [ "launcher/AgentWindows.js" ];
  "launcher/Applications.qml" = [
    "FileFacts.js"
    "Fuzzy.js"
    "launcher/Captured.js"
    "launcher/Order.js"
    "launcher/Program.js"
    "launcher/Recent.js"
  ];
  "launcher/AnswersPassed.js" = [ "launcher/AnswersUngiven.js" ];
  "launcher/ApplicationsPlaying.qml" = [ "launcher/Media.js" ];
  "launcher/ApplicationsRecents.qml" = [
    "launcher/Program.js"
    "launcher/Recent.js"
  ];
  "launcher/ApplicationsWindows.qml" = [ "launcher/HeldWindows.js" ];
  "launcher/Arrowed.js" = [ "launcher/Most.js" ];
  "launcher/Ask.qml" = [
    "Fuzzy.js"
    "launcher/TalkOn.js"
  ];
  "launcher/Awaited.js" = [
    "launcher/Pacing.js"
    "launcher/Trials.js"
  ];
  "launcher/ByEar.js" = [ "launcher/Numbers.js" ];
  "launcher/Calculator.qml" = [ "launcher/Numbers.js" ];
  "launcher/Capture.qml" = [
    "FileFacts.js"
    "Fuzzy.js"
    "launcher/Captured.js"
    "launcher/HeldWindows.js"
    "launcher/Order.js"
    "launcher/Recent.js"
  ];
  "launcher/Captured.js" = [
    "FileFacts.js"
    "When.js"
    "launcher/Recent.js"
  ];
  "launcher/CarryBack.js" = [
    "QuestId.js"
    "launcher/KeysServed.js"
  ];
  "launcher/ChangesPresented.js" = [ "launcher/Presented.js" ];
  "launcher/Characters.qml" = [ "launcher/Characters.js" ];
  "launcher/Clocks.qml" = [
    "launcher/Ago.js"
    "launcher/Keeping.js"
    "launcher/Moment.js"
    "launcher/NowDrawers.js"
    "launcher/Zones.js"
  ];
  "launcher/Cloud.js" = [
    "launcher/Presented.js"
    "launcher/Sprouting.js"
  ];
  "launcher/Displays.qml" = [
    "Fuzzy.js"
    "Hearing.js"
    "launcher/ActsSaid.js"
    "launcher/Order.js"
    "launcher/Seen.js"
  ];
  "launcher/Code.qml" = [
    "Fuzzy.js"
    "launcher/CodeLinks.js"
  ];
  "launcher/Doors.qml" = [
    "launcher/Doors.js"
    "launcher/MeshAddress.js"
    "launcher/Reached.js"
    "launcher/ReadyRows.js"
  ];
  "launcher/DrawerSaid.js" = [
    "launcher/Pacing.js"
    "launcher/Presented.js"
    "launcher/Thread.js"
  ];
  "launcher/Emoji.qml" = [
    "launcher/EmojiDrawer.js"
    "launcher/EmojiSearch.js"
    "launcher/ReadyRows.js"
  ];
  "launcher/EmojiSearch.js" = [ "Fuzzy.js" ];
  "launcher/Explainer.qml" = [ "launcher/Explaining.js" ];
  "launcher/Explaining.js" = [ "launcher/OnSelection.js" ];
  "launcher/Fading.js" = [ "launcher/Rank.js" ];
  "launcher/Felt.js" = [ "launcher/Pacing.js" ];
  "launcher/Firmware.qml" = [ "launcher/Seen.js" ];
  "launcher/ForYou.js" = [ "launcher/Order.js" ];
  "launcher/ForYouFilter.js" = [
    "launcher/ForYouKinds.js"
    "launcher/Order.js"
  ];
  "launcher/ForYouGone.js" = [ "launcher/ForYouAsks.js" ];
  "launcher/Headings.js" = [ "Operators.js" ];
  "launcher/Heat.qml" = [ "launcher/Seen.js" ];
  "launcher/Held.js" = [ "launcher/Thrown.js" ];
  "launcher/Home.qml" = [
    "Fuzzy.js"
    "launcher/NameOrWords.js"
  ];
  "launcher/HomeNetwork.js" = [ "launcher/Numbers.js" ];
  "launcher/Keeping.js" = [ "launcher/Numbers.js" ];
  "launcher/KeyMap.qml" = [
    "Fuzzy.js"
    "launcher/KeyGroups.js"
    "launcher/KeyLayers.js"
  ];
  "launcher/Keyboard.qml" = [
    "Fuzzy.js"
    "launcher/Keyboards.js"
  ];
  "launcher/Keyboards.qml" = [
    "launcher/KeyCounts.js"
    "launcher/Keyboards.js"
  ];
  "launcher/KeysServed.js" = [
    "launcher/KeysSaid.js"
    "launcher/Presented.js"
  ];
  "launcher/Laps.js" = [ "launcher/Presented.js" ];
  "launcher/Lately.js" = [ "launcher/Order.js" ];
  "launcher/Letter.qml" = [
    "Bands.js"
    "Reading.js"
  ];
  "launcher/LetterPile.qml" = [
    "launcher/Ago.js"
    "launcher/AskChanged.js"
    "launcher/ForYouAsks.js"
    "launcher/Letters.js"
    "launcher/TalkAnswers.js"
  ];
  "launcher/Letters.js" = [ "launcher/Order.js" ];
  "launcher/Light.qml" = [ "launcher/Numbers.js" ];
  "launcher/LookStands.js" = [
    "launcher/LookCopies.js"
    "launcher/LookPlaces.js"
    "launcher/Looks.js"
  ];
  "launcher/LookWants.js" = [
    "launcher/ForYou.js"
    "launcher/LookCopies.js"
    "launcher/LookForm.js"
    "launcher/LookPlaces.js"
    "launcher/Looks.js"
    "launcher/Raised.js"
    "launcher/Shows.js"
  ];
  "launcher/Looks.js" = [
    "launcher/ForYou.js"
    "launcher/LookForm.js"
    "launcher/MeshAddress.js"
    "launcher/Order.js"
    "launcher/Raised.js"
  ];
  "launcher/Machine.js" = [ "launcher/Numbers.js" ];
  "launcher/Machine.qml" = [
    "HeardOf.js"
    "launcher/Holders.js"
    "launcher/HomeNetwork.js"
    "launcher/Interfaces.js"
    "launcher/Order.js"
  ];
  "launcher/Machines.qml" = [
    "Fuzzy.js"
    "When.js"
    "launcher/NameOrWords.js"
    "launcher/RealmMachines.js"
  ];
  "launcher/Makings.js" = [ "launcher/Pacing.js" ];
  "launcher/Media.js" = [ "Music.js" ];
  "launcher/Moment.js" = [ "launcher/Numbers.js" ];
  "launcher/Most.js" = [ "launcher/Order.js" ];
  "launcher/MyceliumPlaces.qml" = [
    "Fuzzy.js"
    "launcher/Mycelium.js"
    "launcher/Pressed.js"
    "launcher/ReadyRows.js"
    "launcher/StartsStopped.js"
  ];
  "launcher/NameOrWords.js" = [ "Fuzzy.js" ];
  "launcher/Nearby.js" = [ "launcher/Order.js" ];
  "launcher/NeedsYou.js" = [ "launcher/Ago.js" ];
  "launcher/Networks.qml" = [
    "launcher/Addresses.js"
    "launcher/Interfaces.js"
    "launcher/Networkd.js"
    "launcher/Numbers.js"
    "launcher/Order.js"
    "launcher/Subnets.js"
  ];
  "launcher/NotPresenting.js" = [ "launcher/Order.js" ];
  "launcher/NoticeAsks.qml" = [
    "launcher/ActsSaid.js"
    "launcher/Awaited.js"
  ];
  "launcher/Now.qml" = [
    "Fuzzy.js"
    "Hearing.js"
    "Kept.js"
    "Marks.js"
    "WaitingCleared.js"
    "When.js"
    "launcher/ActsSaid.js"
    "launcher/Ago.js"
    "launcher/AnswersPassed.js"
    "launcher/AnswersUngiven.js"
    "launcher/AskChanged.js"
    "launcher/AskLife.js"
    "launcher/ForYou.js"
    "launcher/ForYouAsks.js"
    "launcher/ForYouCells.js"
    "launcher/ForYouClears.js"
    "launcher/ForYouDrawers.js"
    "launcher/ForYouFilter.js"
    "launcher/ForYouGone.js"
    "launcher/ForYouKinds.js"
    "launcher/ForYouLater.js"
    "launcher/Here.js"
    "launcher/Keeping.js"
    "launcher/Lately.js"
    "launcher/Letters.js"
    "launcher/LookCopies.js"
    "launcher/LookForm.js"
    "launcher/LookPlaces.js"
    "launcher/LookStands.js"
    "launcher/LookWants.js"
    "launcher/Looks.js"
    "launcher/Moment.js"
    "launcher/NeedsYou.js"
    "launcher/NotPresenting.js"
    "launcher/NowGroups.js"
    "launcher/Order.js"
    "launcher/PlaceRow.js"
    "launcher/Presented.js"
    "launcher/RowsCounted.js"
    "launcher/SessionRow.js"
    "launcher/Showing.js"
    "launcher/Sprouting.js"
    "launcher/TalkAnswers.js"
    "launcher/TalkSentOn.js"
    "pieces/Holding.js"
  ];
  "launcher/NowGroups.js" = [ "launcher/Order.js" ];
  "launcher/OnSelection.qml" = [
    "Fuzzy.js"
    "launcher/KeysServed.js"
    "launcher/OnSelection.js"
  ];
  "launcher/Openings.js" = [ "launcher/Presented.js" ];
  "launcher/Orchestrators.qml" = [
    "launcher/AnswerIds.js"
    "launcher/MeshAddress.js"
    "launcher/Order.js"
  ];
  "launcher/Pacing.js" = [
    "launcher/Order.js"
    "launcher/Thread.js"
  ];
  "launcher/PastNotices.qml" = [
    "Fuzzy.js"
    "launcher/Notice.js"
  ];
  "launcher/Power.qml" = [ "launcher/Seen.js" ];
  "launcher/Presented.js" = [
    "launcher/KeysSaid.js"
    "launcher/Pacing.js"
  ];
  "launcher/Pressed.js" = [ "launcher/Sprouting.js" ];
  "launcher/Program.js" = [
    "FileFacts.js"
    "launcher/Numbers.js"
  ];
  "launcher/Provider.qml" = [
    "Fuzzy.js"
    "ProgramGlyphs.js"
    "launcher/Asking.js"
    "launcher/HeldWindows.js"
    "launcher/Member.js"
    "launcher/Numbers.js"
    "launcher/RowsTold.js"
  ];
  "launcher/Quests.qml" = [
    "Fuzzy.js"
    "When.js"
    "launcher/Order.js"
    "launcher/RealmMachines.js"
    "launcher/RowsTold.js"
  ];
  "launcher/Queue.qml" = [
    "Fuzzy.js"
    "launcher/Numbers.js"
    "launcher/Order.js"
  ];
  "launcher/ReadyRows.js" = [
    "When.js"
    "launcher/ActForms.js"
    "launcher/Ago.js"
    "launcher/Interfaces.js"
  ];
  "launcher/ReadyRows.qml" = [
    "Confirm.js"
    "Fuzzy.js"
    "launcher/ActForms.js"
    "launcher/ActsSaid.js"
    "launcher/Beneath.js"
    "launcher/FirstRead.js"
    "launcher/Found.js"
    "launcher/KeysServed.js"
    "launcher/Moved.js"
    "launcher/Presented.js"
    "launcher/ReadyRows.js"
    "launcher/SearchStands.js"
    "launcher/Thrown.js"
  ];
  "launcher/RealmMachines.js" = [
    "launcher/Machine.js"
    "launcher/Order.js"
  ];
  "launcher/Receptors.qml" = [
    "Fuzzy.js"
    "When.js"
    "launcher/NameOrWords.js"
    "launcher/ReceptorRows.js"
  ];
  "launcher/Reached.js" = [
    "Operators.js"
    "launcher/Catalogue.js"
  ];
  "launcher/Recent.js" = [ "launcher/Order.js" ];
  "launcher/Recents.qml" = [ "launcher/Recents.js" ];
  "launcher/Runs.qml" = [
    "Fuzzy.js"
    "PiSource.js"
    "launcher/KeysServed.js"
    "launcher/Order.js"
  ];
  "launcher/SessionRow.js" = [ "launcher/Shows.js" ];
  "launcher/Showing.js" = [ "launcher/Order.js" ];
  "launcher/Sound.qml" = [
    "Fuzzy.js"
    "launcher/Ago.js"
    "launcher/ByEar.js"
    "launcher/ForYou.js"
    "launcher/Order.js"
    "launcher/ReadyRows.js"
    "launcher/Sounds.js"
    "launcher/Targets.js"
  ];
  "launcher/Spend.qml" = [
    "Fuzzy.js"
    "launcher/SpendNow.js"
  ];
  "launcher/StartsLeft.qml" = [
    "Kept.js"
    "When.js"
    "launcher/ForYou.js"
    "launcher/ForYouKeys.js"
    "launcher/Openings.js"
    "launcher/Presented.js"
    "launcher/Sprouting.js"
    "launcher/StartSaid.js"
    "launcher/StartsLeft.js"
  ];
  "launcher/StartsStopped.js" = [ "launcher/Sprouting.js" ];
  "launcher/Sprouting.js" = [ "launcher/Presented.js" ];
  "launcher/Stepped.js" = [ "launcher/Order.js" ];
  "launcher/Subnets.js" = [
    "launcher/Addresses.js"
    "launcher/Numbers.js"
  ];
  "launcher/TalkAnswers.js" = [
    "TalkLine.js"
    "launcher/Raised.js"
  ];
  "launcher/TalkOn.js" = [ "launcher/Order.js" ];
  "launcher/TalkReceipts.js" = [
    "launcher/TalkAnswers.js"
    "launcher/TalkSentOn.js"
  ];
  "launcher/TalkSentOn.js" = [
    "Told.js"
    "launcher/TalkAnswers.js"
  ];
  "launcher/Timers.qml" = [
    "Fuzzy.js"
    "launcher/KeysServed.js"
    "launcher/Timing.js"
  ];
  "launcher/Today.qml" = [
    "launcher/Moment.js"
    "launcher/NowDrawers.js"
    "launcher/Numbers.js"
  ];
  "launcher/Traffic.qml" = [
    "launcher/Interfaces.js"
    "launcher/Machine.js"
    "launcher/Numbers.js"
    "launcher/Order.js"
    "launcher/Traffic.js"
  ];
  "launcher/Trials.js" = [ "launcher/RowsKept.js" ];
  "launcher/Vendors.qml" = [ "launcher/Addresses.js" ];
  "launcher/Waits.js" = [ "launcher/Numbers.js" ];
  "launcher/Waits.qml" = [
    "launcher/Numbers.js"
    "launcher/Waits.js"
  ];
  "launcher/Weather.qml" = [
    "launcher/Moment.js"
    "launcher/NowDrawers.js"
    "launcher/Numbers.js"
  ];
  "launcher/Wheres.js" = [
    "launcher/Presented.js"
    "launcher/Sprouting.js"
  ];
  "launcher/WindowTargets.qml" = [ "launcher/HeldWindows.js" ];
  "launcher/Windows.qml" = [
    "Fuzzy.js"
    "launcher/AgentWindows.js"
    "launcher/HeldWindows.js"
    "launcher/KeyLayers.js"
    "launcher/Order.js"
  ];
  "launcher/Wireless.qml" = [
    "Fuzzy.js"
    "launcher/ActForms.js"
    "launcher/ActsSaid.js"
    "launcher/KeysServed.js"
    "launcher/Order.js"
    "launcher/ReadyRows.js"
    "launcher/WirelessPlate.js"
  ];
  "pieces/AwayMark.js" = [ "When.js" ];
  "pieces/Disk.qml" = [
    "FileFacts.js"
    "launcher/ReadyRows.js"
    "pieces/DiskWords.js"
    "pieces/Drawers.js"
  ];
  "pieces/DiskWords.js" = [ "pieces/AwayMark.js" ];
  "pieces/Drawers.js" = [ "FileFacts.js" ];
  "pieces/MarkedAway.qml" = [
    "launcher/Sprouting.js"
    "pieces/AwayKeys.js"
    "pieces/AwayMark.js"
    "pieces/Drawers.js"
  ];
  "pieces/Waiting.qml" = [
    "launcher/Lately.js"
    "pieces/Drawers.js"
  ];
}
