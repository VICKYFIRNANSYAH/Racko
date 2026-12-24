; SPDX-License-Identifier: GPL-3.0-only
; Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.
;
; The Windows installer, built with Inno Setup 6 after `cargo build --release`:
;   ISCC installer\racko.iss

#ifndef Version
  #define Version "0.3.0"
#endif

[Setup]
AppId={{6B7E2C1A-9F3D-4E8B-A5C4-2D1F8E9A7B30}
AppName=Racko
AppVersion={#Version}
AppPublisher=VICKYFIRNANSYAH
AppPublisherURL=https://github.com/VICKYFIRNANSYAH/Racko
; for one user by default, so that no administrator is needed
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\Racko
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=Racko-{#Version}-setup
SetupIconFile=..\assets\racko.ico
UninstallDisplayIcon={app}\racko.exe
UninstallDisplayName=Racko
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\racko.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\NOTICE"; DestDir: "{app}"; DestName: "NOTICE.txt"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Racko"; Filename: "{app}\racko.exe"
Name: "{autodesktop}\Racko"; Filename: "{app}\racko.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\racko.exe"; Description: "{cm:LaunchProgram,Racko}"; Flags: nowait postinstall skipifsilent

[Code]
// "start Racko when I sign in" must not outlive the program
procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usPostUninstall then
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Racko');
end;
