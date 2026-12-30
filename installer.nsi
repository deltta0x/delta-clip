Unicode true
!include "MUI2.nsh"
Name "DELTA CLIP"
!searchparse /file Cargo.toml 'version = "' VERSION '"'
OutFile "DELTA CLIP v${VERSION} Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\DELTA CLIP"
RequestExecutionLevel user
AllowSkipFiles off ; a silent update must fail rather than leave the old program
SetCompressor /SOLID lzma
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DELTA CLIP"
!define MUI_ICON "delta-clip.ico"
!define MUI_UNICON "delta-clip.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\DELTA CLIP.exe"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"
; Name, publisher and version in the setup's file properties.
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "DELTA CLIP"
VIAddVersionKey "CompanyName" "DELTTA"
VIAddVersionKey "FileDescription" "DELTA CLIP Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 DELTTA"
Section
  ; Force it: a tray app ignores a polite close, and a running exe can't be replaced.
  nsExec::Exec 'taskkill /F /IM "DELTA CLIP.exe"'
  Sleep 1000
  SetOutPath "$INSTDIR"
  File "/oname=DELTA CLIP.exe" "target/x86_64-pc-windows-gnu/release/delta-clip.exe"
  File "LICENSE"
  File "THIRD-PARTY-NOTICES.txt"
  File /oname=delta-clip.ico "delta-clip.ico"
  Delete "$SMPROGRAMS\DELTA CLIP.lnk"
  Delete "$DESKTOP\DELTA CLIP.lnk"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\DELTA CLIP.lnk" "$INSTDIR\DELTA CLIP.exe" "" "$INSTDIR\delta-clip.ico" 0
  CreateShortcut "$DESKTOP\DELTA CLIP.lnk" "$INSTDIR\DELTA CLIP.exe" "" "$INSTDIR\delta-clip.ico" 0
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "DELTA CLIP"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "DELTTA"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\delta-clip.ico"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  ; Make Explorer reload shortcut icons.
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
; A silent run is the in-app updater: open the app again afterwards, and also if
; the install failed, so the user isn't left with nothing running.
Function .onInstSuccess
  IfSilent 0 +2
    Exec '"$INSTDIR\DELTA CLIP.exe"'
FunctionEnd
Function .onInstFailed
  IfSilent 0 +2
    Exec '"$INSTDIR\DELTA CLIP.exe"'
FunctionEnd
Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM "DELTA CLIP.exe"'
  Delete "$INSTDIR\DELTA CLIP.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\delta-clip.ico"
  Delete "$INSTDIR\LICENSE-GPL2"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\DELTA CLIP.lnk"
  Delete "$DESKTOP\DELTA CLIP.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "DELTA CLIP"
  DeleteRegKey HKCU "${UNKEY}"
SectionEnd
