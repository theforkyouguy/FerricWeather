; FerricWeather per-user installer. No administrator rights, security changes,
; network downloads, or automatic startup entries are requested.
Unicode true
Name "FerricWeather 1.1"
Caption "FerricWeather Setup"
RequestExecutionLevel user
InstallDir "$APPDATA\FerricWeather"
SetCompressor /SOLID lzma
SetDatablockOptimize on
XPStyle on

!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!ifndef APP_EXE
  !define APP_EXE "${__FILEDIR__}\..\target\release\ferric-weather.exe"
!endif
!ifndef NOTICES
  !define NOTICES "${__FILEDIR__}\ThirdPartyNotices.txt"
!endif
!ifndef OUTPUT
  !define OUTPUT "${__FILEDIR__}\..\downloads\FerricWeather_Setup_v1.1.1.exe"
!endif
OutFile "${OUTPUT}"
Icon "${__FILEDIR__}\..\assets\ferricweather.ico"
UninstallIcon "${__FILEDIR__}\..\assets\ferricweather.ico"
VIProductVersion "1.1.1.0"
VIAddVersionKey /LANG=1033 "ProductName" "FerricWeather"
VIAddVersionKey /LANG=1033 "ProductVersion" "1.1.1"
VIAddVersionKey /LANG=1033 "FileVersion" "1.1.1.0"
VIAddVersionKey /LANG=1033 "FileDescription" "FerricWeather per-user installer"
VIAddVersionKey /LANG=1033 "CompanyName" "FerricWeather contributors"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 FerricWeather contributors"
VIAddVersionKey /LANG=1033 "OriginalFilename" "FerricWeather_Setup_v1.1.1.exe"

!define MUI_ABORTWARNING
!define MUI_ICON "${__FILEDIR__}\..\assets\ferricweather.ico"
!define MUI_UNICON "${__FILEDIR__}\..\assets\ferricweather.ico"
!define MUI_WELCOMEPAGE_TITLE "Welcome to FerricWeather"
!define MUI_WELCOMEPAGE_TEXT "FerricWeather installs for your account in Roaming AppData, adds a Start menu shortcut and registers an uninstall entry. It does not require administrator rights, create a startup entry, change Windows security settings or detect your location.$\r$\n$\r$\nAfter launch, choose a city or postal code. Search and weather queries are sent to Open-Meteo/GeoNames; lunar event dates are sent to the US Naval Observatory. Preferences stay on your device.$\r$\n$\r$\nThe full application and data terms are included with the installation."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\FerricWeather.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch FerricWeather"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
    SetShellVarContext current
    SetRegView 64
    StrCpy $INSTDIR "$APPDATA\FerricWeather"
    ${IfNot} ${RunningX64}
        MessageBox MB_OK|MB_ICONSTOP "FerricWeather requires 64-bit Windows 10 or Windows 11."
        Abort
    ${EndIf}
    ${IfNot} ${AtLeastWin10}
        MessageBox MB_OK|MB_ICONSTOP "FerricWeather requires Windows 10 or Windows 11."
        Abort
    ${EndIf}
    Call CloseCheck
FunctionEnd

Function CloseCheck
check:
    FindWindow $0 "FerricWeatherPanelV1"
    StrCmp $0 0 done
    IfSilent abort
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "FerricWeather is still open. Right-click its weather panel and choose Exit, then click Retry. Setup will not forcibly close it." IDRETRY check
abort:
    SetErrorLevel 2
    Abort
done:
FunctionEnd

Section "FerricWeather" SEC_MAIN
    SetShellVarContext current
    SetRegView 64
    ; Recheck immediately before copying to avoid updating a running executable.
    Call CloseCheck
    SetOutPath "$INSTDIR"
    SetOverwrite on
    ClearErrors
    File /oname=FerricWeather.exe "${APP_EXE}"
    File /oname=README.md "${__FILEDIR__}\..\README.md"
    File /oname=LICENSE.txt "${__FILEDIR__}\..\LICENSE"
    File /oname=NOTICE.md "${__FILEDIR__}\..\NOTICE.md"
    File /oname=ThirdPartyNotices.txt "${NOTICES}"
    IfErrors install_error
    ClearErrors
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    IfErrors install_error

    CreateDirectory "$SMPROGRAMS\FerricWeather"
    ClearErrors
    CreateShortCut "$SMPROGRAMS\FerricWeather\FerricWeather.lnk" "$INSTDIR\FerricWeather.exe" "" "$INSTDIR\FerricWeather.exe" 0 SW_SHOWNORMAL "" "Weather and lunar desktop panel"
    IfErrors install_error
    CreateShortCut "$SMPROGRAMS\FerricWeather\Uninstall FerricWeather.lnk" "$INSTDIR\Uninstall.exe"
    IfErrors install_error
    ClearErrors
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "DisplayName" "FerricWeather"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "DisplayVersion" "1.1.1"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "Publisher" "FerricWeather contributors"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "DisplayIcon" "$INSTDIR\FerricWeather.exe,0"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "QuietUninstallString" '$\"$INSTDIR\Uninstall.exe$\" /S'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "URLInfoAbout" "https://github.com/theforkyouguy/FerricWeather"
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "NoModify" 1
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "NoRepair" 1
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather" "EstimatedSize" 1024
    IfErrors install_error
    Goto install_done
install_error:
    SetErrorLevel 1
    MessageBox MB_OK|MB_ICONSTOP "Setup could not finish writing the files or shortcuts. Check access to your Roaming AppData folder, then run Setup again."
    Abort
install_done:
SectionEnd

Function un.onInit
    SetShellVarContext current
    SetRegView 64
    StrCmp $INSTDIR "$APPDATA\FerricWeather" +3
        MessageBox MB_OK|MB_ICONSTOP "This uninstaller only removes FerricWeather from the current account's standard installation folder."
        Abort
check:
    FindWindow $0 "FerricWeatherPanelV1"
    StrCmp $0 0 done
    IfSilent abort
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Please close FerricWeather from its right-click menu before uninstalling." IDRETRY check
abort:
    SetErrorLevel 2
    Abort
done:
FunctionEnd

Section "Uninstall"
    SetShellVarContext current
    SetRegView 64
    StrCmp $INSTDIR "$APPDATA\FerricWeather" +2
        Abort
    ; Only remove the startup registration when it refers to this installed app.
    ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "FerricWeather"
    StrCmp $0 '$\"$INSTDIR\FerricWeather.exe$\"' remove_run skip_run
remove_run:
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "FerricWeather"
skip_run:
    ClearErrors
    Delete "$INSTDIR\FerricWeather.exe"
    IfErrors uninstall_error
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\NOTICE.md"
    Delete "$INSTDIR\ThirdPartyNotices.txt"
    Delete "$SMPROGRAMS\FerricWeather\FerricWeather.lnk"
    Delete "$SMPROGRAMS\FerricWeather\Uninstall FerricWeather.lnk"
    RMDir "$SMPROGRAMS\FerricWeather"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FerricWeather"
    ; Keep location/accent unless explicitly requested. No recursive deletion.
    IfSilent keep_preferences
    MessageBox MB_YESNO|MB_DEFBUTTON2|MB_ICONQUESTION "Also remove your saved location and appearance preferences? Choose No to keep them for a future installation." IDNO keep_preferences
    Delete "$LOCALAPPDATA\FerricWeather\position.json"
    Delete "$LOCALAPPDATA\FerricWeather\position.tmp"
    RMDir "$LOCALAPPDATA\FerricWeather"
keep_preferences:
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
    Goto uninstall_done
uninstall_error:
    SetErrorLevel 1
    MessageBox MB_OK|MB_ICONSTOP "FerricWeather executable is in use or could not be removed. Close it and retry."
    Abort
uninstall_done:
SectionEnd
