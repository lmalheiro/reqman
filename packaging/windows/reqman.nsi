; reqman's installer for Windows 11 (SDS-ARCH.PLATFORMS-04): reqman's
; programs, and those that they run (ADR-ARCH.INSTALL-01), for the user who
; installs them, on a machine where nothing else is installed.
;
;     makensis /DVERSION=0.1.0 /DSTAGE=C:\path\to\stage /DOUTFILE=C:\path\to\reqman.exe packaging\windows\reqman.nsi
;
; STAGE holds reqman-desktop.exe, reqman.exe and reqman-editor.exe, with the
; directories that fetch.ps1 lays out beside them.

; IMP-PACKAGE.INSTALLER-01: satisfy SDS-ARCH.PLATFORMS-04 partial: the installer for Windows 11, with the entries of FDS-ARCH.WINDOW-01 in the menu and among the applications for LaTeX files; built by release.yml, which installs it on Windows Server 2025; not yet tried on Windows 11

Unicode true
ManifestDPIAware true
!include "MUI2.nsh"

!ifndef VERSION
  !error "Name the version: /DVERSION=..."
!endif
!ifndef STAGE
  !error "Name the directory of what the installer holds: /DSTAGE=..."
!endif
!ifndef OUTFILE
  !define OUTFILE "reqman-${VERSION}-windows-x86_64.exe"
!endif

!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\reqman"
!define OPENER '"$INSTDIR\reqman-desktop.exe" "%1"'

Name "reqman"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\reqman"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "reqman ${VERSION}"

!define MUI_FINISHPAGE_RUN "$INSTDIR\reqman-desktop.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open a specification"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "reqman"
  SetOutPath "$INSTDIR"
  File /r "${STAGE}\*"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\reqman.lnk" "$INSTDIR\reqman-desktop.exe"

  ; Among the applications that open a LaTeX file.
  WriteRegStr HKCU "Software\Classes\reqman.tex" "" "LaTeX specification"
  WriteRegStr HKCU "Software\Classes\reqman.tex\shell\open\command" "" '${OPENER}'
  WriteRegStr HKCU "Software\Classes\.tex\OpenWithProgids" "reqman.tex" ""
  WriteRegStr HKCU "Software\Classes\Applications\reqman-desktop.exe" "FriendlyAppName" "reqman"
  WriteRegStr HKCU "Software\Classes\Applications\reqman-desktop.exe\SupportedTypes" ".tex" ""
  WriteRegStr HKCU "Software\Classes\Applications\reqman-desktop.exe\shell\open\command" "" '${OPENER}'

  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "reqman"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\reqman-desktop.exe"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  ; The file manager reads the associations again.
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

; Only what the installer put there goes: the user may have chosen a
; directory that holds more.
Section "Uninstall"
  Delete "$SMPROGRAMS\reqman.lnk"
  DeleteRegValue HKCU "Software\Classes\.tex\OpenWithProgids" "reqman.tex"
  DeleteRegKey HKCU "Software\Classes\reqman.tex"
  DeleteRegKey HKCU "Software\Classes\Applications\reqman-desktop.exe"
  DeleteRegKey HKCU "${UNINSTALL}"
  Delete "$INSTDIR\reqman-desktop.exe"
  Delete "$INSTDIR\reqman.exe"
  Delete "$INSTDIR\reqman-editor.exe"
  RMDir /r "$INSTDIR\tex"
  RMDir /r "$INSTDIR\poppler"
  RMDir /r "$INSTDIR\python"
  RMDir /r "$INSTDIR\graphviz"
  RMDir /r "$INSTDIR\git"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
