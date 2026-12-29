; The installer for Windows. It is for the user who runs it, so it needs no administrator, and it changes nothing for others.
Unicode true
SetCompressor /SOLID lzma
!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\PointSlate"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"

Name "PointSlate"
OutFile "${OUT}"
RequestExecutionLevel user
ManifestDPIAware true
InstallDir "$LOCALAPPDATA\Programs\PointSlate"
BrandingText "PointSlate ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "PointSlate"
VIAddVersionKey CompanyName "dlnkd"
VIAddVersionKey FileDescription "PointSlate Setup"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey LegalCopyright "Copyright 2026 dlnkd, MIT license"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${SIDE}"
!define MUI_COMPONENTSPAGE_NODESC
!define MUI_COMPONENTSPAGE_TEXT_TOP "PointSlate installs for you only, and needs no administrator."
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\bin\pointslate.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start PointSlate now"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; PointSlate saves every change right away, so it can be stopped at any time. While it runs, Windows keeps its files.
!macro STOP
  nsExec::Exec '"$SYSDIR\taskkill.exe" /f /im pointslate.exe'
  Pop $0
  ${If} $0 == 0
    Sleep 700
  ${EndIf}
!macroend

; Only what the installer brings, and not the whole folder: someone may have put something of their own there.
!macro CLEAR
  RMDir /r "$INSTDIR\bin"
  RMDir /r "$INSTDIR\share"
  RMDir /r "$INSTDIR\licenses"
  Delete "$INSTDIR\LICENSE.txt"
!macroend

Section "PointSlate"
  SectionIn RO
  !insertmacro STOP
  !insertmacro CLEAR
  SetOutPath "$INSTDIR"
  File /r "${FROM}/*"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\PointSlate.lnk" "$INSTDIR\bin\pointslate.exe" "" "" "" SW_SHOWNORMAL "" "Shortcut buttons that float over your windows"
  WriteRegStr HKCU "${KEY}" "DisplayName" "PointSlate"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\bin\pointslate.exe"
  WriteRegStr HKCU "${KEY}" "Publisher" "dlnkd"
  WriteRegStr HKCU "${KEY}" "URLInfoAbout" "https://dlnkd.com"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
SectionEnd

Section /o "Start it when I sign in" START
  WriteRegStr HKCU "${RUN}" "PointSlate" '"$INSTDIR\bin\pointslate.exe"'
SectionEnd

; An update keeps what was chosen the last time. Unticking it takes it away.
Function .onInit
  ReadRegStr $0 HKCU "${RUN}" "PointSlate"
  ${If} $0 != ""
    !insertmacro SelectSection ${START}
  ${EndIf}
FunctionEnd

Section -forget
  ${IfNot} ${SectionIsSelected} ${START}
    DeleteRegValue HKCU "${RUN}" "PointSlate"
  ${EndIf}
SectionEnd

Section Uninstall
  !insertmacro STOP
  !insertmacro CLEAR
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\PointSlate.lnk"
  DeleteRegKey HKCU "${KEY}"
  DeleteRegValue HKCU "${RUN}" "PointSlate"
  MessageBox MB_YESNO|MB_DEFBUTTON2|MB_ICONQUESTION "Delete your slates and settings too?" /SD IDNO IDNO done
    RMDir /r "$LOCALAPPDATA\pointslate"
  done:
SectionEnd
