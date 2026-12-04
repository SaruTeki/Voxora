# Building the Windows launcher

The portable release includes CPython, dependencies and models next to the sources. Install dependencies from `requirements-lock.txt` in the portable Python runtime. Include Microsoft Edge WebView2 as a documented prerequisite.

Compile `Launcher.cs` with a Windows .NET Framework C# compiler, referencing System.Windows.Forms, targeting a Windows GUI application and using icon.ico. For example, from a developer command prompt:

```text
csc /target:winexe /reference:System.Windows.Forms.dll /win32icon:icon.ico /out:Voxora.exe Launcher.cs
```

Before distributing, remove settings.json, profiles.json, caches, locks, logs and exported transcripts. Retain the Python package license notices and model metadata. Validate both audio channels, separate exports, and archive integrity. Publish application and model archives separately, each below 2 GiB.

## Online setup bootstrapper (1.5+)

`Installer.cs` is a Windows .NET Framework GUI bootstrapper. Compile with references to System.Windows.Forms, System.Drawing, System.Net.Http, System.IO.Compression, System.IO.Compression.FileSystem and Microsoft.CSharp. Build the runtime-only ZIP first, set its SHA-256 in `PayloadHash`, and use the matching Release URL in `PayloadUrl` before compiling. Do not include Installer.cs inside that payload (this avoids a circular hash). The compiled setup verifies the full payload before installation. It verifies Microsoft's Authenticode signature on the official WebView2 bootstrapper before running it if required. The application stores installed settings/models separately in LocalAppData/Voxora.
