; Installer hooks for the NSIS bundle (tauri.bundle.conf.json).
;
; Adds the install folder to the user's PATH so agents can run `oxisort-cli`
; from any terminal, and takes it out again on uninstall. PowerShell edits the
; registry value as stored and touches no other entry, so they keep their
; %VARIABLES% and order; the
; folder reaches it through an environment variable, so quotes in it are safe.

!macro OXISORT_EDIT_PATH ACTION
  System::Call 'Kernel32::SetEnvironmentVariable(t "OXISORT_DIR", t "$INSTDIR")i'
  Push $0
  nsExec::Exec `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$d = $$env:OXISORT_DIR; $$k = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment'); $$p = $$k.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames); $$parts = @(if ($$p) { $$p -split ';' | Where-Object { $$_.TrimEnd('\') -ne $$d.TrimEnd('\') } });if ('${ACTION}' -eq 'add') { $$parts += $$d }; $$k.SetValue('Path', ($$parts -join ';'), [Microsoft.Win32.RegistryValueKind]::ExpandString)"`
  Pop $0
  Pop $0
  ; HWND_BROADCAST, WM_SETTINGCHANGE: new terminals pick up the PATH.
  SendMessage 0xFFFF 0x1A 0 "STR:Environment" /TIMEOUT=5000
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro OXISORT_EDIT_PATH add
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro OXISORT_EDIT_PATH remove
!macroend
