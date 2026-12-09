; specs/004-network-drives FR-018: remove the network drives, their saved credential and the Intranet zone
; entry before the files go. The launcher always exits 0 here, so a failure never blocks the uninstall.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --cleanup-drives'
!macroend
