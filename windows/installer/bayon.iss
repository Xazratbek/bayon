; The installer: iscc /DVersion=0.3.0 windows\installer\bayon.iss   (after scripts/windows.sh has filled dist\windows)
; Per user, so that no administrator is needed.
#ifndef Version
  #define Version "0.0.0"
#endif

[Setup]
AppId={{6B1E3C1A-6E0B-4B52-9C0B-0B7A40BA7017}
AppName=Bayon
AppVersion={#Version}
AppPublisher=Bayon
AppPublisherURL=https://github.com/Xazratbek/bayon
AppUpdatesURL=https://github.com/Xazratbek/bayon/releases/latest
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Bayon
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableReadyPage=yes
WizardStyle=modern
SetupIconFile=..\..\app\icon\bayon.ico
UninstallDisplayIcon={app}\Bayon.exe
OutputDir=..\..\dist
OutputBaseFilename=Bayon-Setup
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
; the running app has this mutex
AppMutex=Local\uz.bayon.app
CloseApplications=yes
ShowLanguageDialog=no

[Messages]
SetupAppTitle=Bayon o‘rnatuvchisi
SetupWindowTitle=Bayon o‘rnatuvchisi
WelcomeLabel1=Bayon’ga xush kelibsiz
ButtonNext=&Davom etish
ButtonBack=&Orqaga
ButtonInstall=&O‘rnatish
ButtonCancel=Bekor qilish
ButtonFinish=&Tayyor
WizardSelectTasks=Qo‘shimcha
SelectTasksDesc=Yana nima qilinsin?
SelectTasksLabel2=Kerakligini belgilang va davom eting.
WizardInstalling=O‘rnatilmoqda
InstallingLabel=Bayon kompyuteringizga o‘rnatilmoqda.
FinishedHeadingLabel=Bayon o‘rnatildi
FinishedLabel=O‘ng Ctrl’ni bosib turib gapiring: matn kursor turgan joyga yoziladi. Sozlamalar soat yonidagi belgida.
FinishedLabelNoIcons=O‘ng Ctrl’ni bosib turib gapiring: matn kursor turgan joyga yoziladi. Sozlamalar soat yonidagi belgida.
ClickFinish=
StatusExtractFiles=Fayllar ko‘chirilmoqda…
ConfirmUninstall=%1 o‘chirilsinmi?
UninstalledAll=%1 o‘chirildi.
SetupAppRunningError=Bayon ishlab turibdi.%n%nUni soat yonidagi belgidan yoping va OK ni bosing.
UninstallAppRunningError=Bayon ishlab turibdi.%n%nUni soat yonidagi belgidan yoping va OK ni bosing.

[Tasks]
Name: autostart; Description: "Kompyuter yonganda Bayon ham ochilsin"
Name: desktopicon; Description: "Ish stoliga belgi qo‘yilsin"; Flags: unchecked

[Files]
Source: "..\..\dist\windows\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{userprograms}\Bayon"; Filename: "{app}\Bayon.exe"
Name: "{userdesktop}\Bayon"; Filename: "{app}\Bayon.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Bayon"; ValueData: """{app}\Bayon.exe"""; Tasks: autostart
; also when it was switched on later, in the settings
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Bayon"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\Bayon.exe"; Description: "Bayon’ni ochish"; Flags: nowait postinstall skipifsilent
