#ifndef AppVersion
  #error AppVersion is required
#endif
#ifndef BinaryPath
  #error BinaryPath is required
#endif

[Setup]
AppId=NoRegret-L.seedance-cli
AppName=Seedance CLI
AppVersion={#AppVersion}
AppPublisher=NoRegret-L
AppPublisherURL=https://github.com/NoRegret-L/seedance-cli
DefaultDirName={localappdata}\Programs\Seedance CLI
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesEnvironment=yes
OutputBaseFilename=seedance-cli-v{#AppVersion}-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName=Seedance CLI

[Files]
Source: "{#BinaryPath}"; DestDir: "{app}"; Flags: ignoreversion

[Code]
const
  EnvKey = 'Environment';
  StateKey = 'Software\NoRegret-L\Seedance CLI';

function HasPathEntry(const Paths, Entry: String): Boolean;
var
  Rest, Item: String;
  P: Integer;
begin
  Result := False;
  Rest := Paths;
  repeat
    P := Pos(';', Rest);
    if P = 0 then Item := Rest else Item := Copy(Rest, 1, P - 1);
    if CompareText(Trim(Item), Entry) = 0 then
    begin
      Result := True;
      Exit;
    end;
    if P > 0 then Delete(Rest, 1, P);
  until P = 0;
end;

procedure AddUserPath;
var
  Paths, Entry, Updated: String;
begin
  Entry := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, EnvKey, 'Path', Paths) then Paths := '';
  if not HasPathEntry(Paths, Entry) then
  begin
    Updated := Paths;
    if (Updated <> '') and (Updated[Length(Updated)] <> ';') then
      Updated := Updated + ';';
    Updated := Updated + Entry;
    if RegWriteExpandStringValue(HKCU, EnvKey, 'Path', Updated) then
    begin
      if not RegWriteStringValue(HKCU, StateKey, 'AddedPath', Entry) then
        Log('Could not record ownership of added PATH entry; uninstall will preserve it.');
    end
    else
      RaiseException('Could not update user PATH.');
  end;
end;

procedure RemoveOwnedPath;
var
  Paths, Entry, Rest, Item, Updated: String;
  P: Integer;
  First, Removed: Boolean;
begin
  if not RegQueryStringValue(HKCU, StateKey, 'AddedPath', Entry) then Exit;
  if not RegQueryStringValue(HKCU, EnvKey, 'Path', Paths) then Exit;
  Rest := Paths;
  Updated := '';
  First := True;
  Removed := False;
  repeat
    P := Pos(';', Rest);
    if P = 0 then Item := Rest else Item := Copy(Rest, 1, P - 1);
    if (not Removed) and (CompareText(Trim(Item), Entry) = 0) then
      Removed := True
    else
    begin
      if not First then Updated := Updated + ';';
      Updated := Updated + Item;
      First := False;
    end;
    if P > 0 then Delete(Rest, 1, P);
  until P = 0;
  if Removed then
    if not RegWriteExpandStringValue(HKCU, EnvKey, 'Path', Updated) then
    begin
      Log('Could not remove owned PATH entry; leaving it for manual cleanup.');
      Exit;
    end;
  RegDeleteValue(HKCU, StateKey, 'AddedPath');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  ResultCode: Integer;
begin
  if CurStep = ssPostInstall then
  begin
    AddUserPath;
    if not Exec(ExpandConstant('{app}\seedance-cli.exe'), 'install-skill',
      '', SW_HIDE, ewWaitUntilTerminated, ResultCode) then
      Log('Could not launch Skill installer. Run seedance-cli install-skill as your own user.')
    else if ResultCode <> 0 then
      Log('Skill preserved or installation failed. Inspect with seedance-cli install-skill.');
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then RemoveOwnedPath;
end;
