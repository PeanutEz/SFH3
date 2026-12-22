; iscc /DVersion=0.1.0 /DSource=<staged folder> /DOutput=<folder> installer.iss
[Setup]
AppId={{6B0B7C0E-5C1D-4F43-9B0A-3D5F0E8A7C31}
AppName=SFH3 Rust
AppVersion={#Version}
DefaultDirName={autopf}\SFH3-Rust
DefaultGroupName=SFH3 Rust
; Installs for the current user, so Windows asks for no administrator rights.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
Compression=lzma2/fast
SolidCompression=yes
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\SFH3-Rust.exe
OutputDir={#Output}
OutputBaseFilename=SFH3-Rust-{#Version}-windows-x64-setup

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion
Source: "icon.ico"; DestDir: "{app}"

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Icons]
Name: "{group}\SFH3 Rust"; Filename: "{app}\SFH3-Rust.exe"; IconFilename: "{app}\icon.ico"
Name: "{group}\SFH3 Rust (compatible graphics)"; Filename: "{app}\Play-compatible.cmd"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\SFH3 Rust"; Filename: "{app}\SFH3-Rust.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\SFH3-Rust.exe"; Description: "{cm:LaunchProgram,SFH3 Rust}"; Flags: nowait postinstall skipifsilent
