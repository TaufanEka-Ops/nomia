; Installer NSIS Countimo Server untuk Windows x64.
; Dibangun oleh scripts/package-server-windows.ps1 (membutuhkan makensis.exe).
Unicode True
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef OUTFILE
  !define OUTFILE "countimo-server_${VERSION}_x64-setup.exe"
!endif
!ifndef SOURCE_ROOT
  !define SOURCE_ROOT "."
!endif
!ifndef PACKAGING
  !define PACKAGING "."
!endif

Name "Countimo Server"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\Countimo Server"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "-NoProfile -ExecutionPolicy Bypass -NoExit -File $\"$INSTDIR\setup-wizard.ps1$\" -InstallDir $\"$INSTDIR$\""
!define MUI_FINISHPAGE_RUN_TEXT "Jalankan Wizard Setup Countimo Server (PostgreSQL, Service, Token Admin & Tunnel)"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Indonesian"

Section "Countimo Server" SecMain
  SetOutPath "$INSTDIR"
  File "${SOURCE_ROOT}\target\release\countimo-server.exe"
  File "${PACKAGING}\countimo.env.example"
  File "${PACKAGING}\CountimoService.cs"
  File "${PACKAGING}\setup-wizard.ps1"
  SetOutPath "$INSTDIR\specs"
  File /r "${SOURCE_ROOT}\specs\*.*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "DisplayName" "Countimo Server"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "Publisher" "Countimo"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer" "NoRepair" 1
SectionEnd

Section "Uninstall"
  ExecWait 'sc.exe stop CountimoServer'
  ExecWait 'sc.exe delete CountimoServer'
  Delete "$INSTDIR\countimo-server.exe"
  Delete "$INSTDIR\CountimoService.exe"
  Delete "$INSTDIR\countimo.env.example"
  Delete "$INSTDIR\CountimoService.cs"
  Delete "$INSTDIR\setup-wizard.ps1"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR\specs"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CountimoServer"
  MessageBox MB_OK "Countimo Server telah dihapus. Data konfigurasi dan backup di C:\ProgramData\Countimo dipertahankan."
SectionEnd
