Option Explicit

Dim files, shell, root, executable
Set files = CreateObject("Scripting.FileSystemObject")
Set shell = CreateObject("WScript.Shell")
root = files.GetParentFolderName(WScript.ScriptFullName)
executable = files.BuildPath(root, "target\release\nanfeng-zhitou.exe")

If Not files.FileExists(executable) Then
    MsgBox "Nanfeng Zhitou EXE was not found. Build the Windows app first; no web preview will open." & vbCrLf & executable, vbExclamation, "Nanfeng Zhitou"
    WScript.Quit 1
End If

shell.CurrentDirectory = root
shell.Run Chr(34) & executable & Chr(34), 1, False
