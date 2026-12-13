; specs/004-network-drives FR-018: remove the network drives, their saved credential and the Intranet zone
; entry before the files go. The launcher always exits 0 here, so a failure never blocks the uninstall.
; An update reinstalls over the old version by running its uninstaller with /UPDATE ($UpdateMode = 1);
; the drives stay then (specs/008-launcher-self-update research R7).
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --cleanup-drives'
  ${EndIf}
!macroend
