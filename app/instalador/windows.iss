; Instalador do piloto para Windows, com o Inno Setup 6. Quem o monta é instalador-windows.yml:
;   ISCC /DVersao=0.1.0 /DPacote=<pasta exportada> /DSaida=<pasta> /DArquivo=<nome sem .exe> windows.iss
; Os textos são os do próprio Inno Setup, em português.

#define Executavel "Armada Atena.exe"

[Setup]
; Nunca mude: é por ele que a versão nova troca a antiga.
AppId={{6B7D1B0E-6E0B-4C0B-9C38-4E2B5B0A7A41}
AppName=Armada Atena: Eco das Estrelas
AppVersion={#Versao}
AppPublisher=Armada Atena
; Só para quem instala, em AppData\Local\Programs: não pede administrador.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Armada Atena
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\{#Executavel}
OutputDir={#Saida}
OutputBaseFilename={#Arquivo}

[Languages]
Name: "pt_BR"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "atalho"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#Pacote}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Armada Atena"; Filename: "{app}\{#Executavel}"
Name: "{autodesktop}\Armada Atena"; Filename: "{app}\{#Executavel}"; Tasks: atalho

[Run]
Filename: "{app}\{#Executavel}"; Description: "{cm:LaunchProgram,Armada Atena}"; Flags: nowait postinstall skipifsilent
