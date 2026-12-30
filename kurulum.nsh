; Güncelleme veya yeniden kurulumda önceki dosya kilidinin açılmasını bekler.
!macro NSIS_HOOK_PREINSTALL
  ${If} $UpdateMode = 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $R1 0
    ${Do}
      ClearErrors
      FileOpen $R2 "$INSTDIR\${MAINBINARYNAME}.exe" a
      ${IfNot} ${Errors}
        FileClose $R2
        ${ExitDo}
      ${EndIf}
      Sleep 250
      IntOp $R1 $R1 + 1
    ${LoopUntil} $R1 >= 60
    ClearErrors
  ${EndIf}
!macroend
