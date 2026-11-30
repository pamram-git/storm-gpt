; STORM installer hooks (lot P13.3, decisions of P of 30/11/2026).
; After the files are copied: the folder of the installer is remembered as a place where the
; geographic pack archives (storm-geo-*.zip) are looked for, and when such archives sit next to
; the installer, STORM opens its geographic data window (world map, choice of packs or theatres)
; before the installer ends. Nothing is shown in a silent install (updates).

!macro NSIS_HOOK_POSTINSTALL
  FileOpen $0 "$INSTDIR\packs-folders.txt" a
  FileSeek $0 0 END
  FileWrite $0 "$EXEDIR$\r$\n"
  FileClose $0
  IfSilent +3
  IfFileExists "$EXEDIR\storm-geo-*.zip" 0 +2
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --packs'
!macroend
