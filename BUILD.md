# Building the Windows launcher

The portable release includes CPython, dependencies and models next to the sources. Install dependencies from `requirements-lock.txt` in the portable Python runtime. Include Microsoft Edge WebView2 as a documented prerequisite.

Compile `Launcher.cs` with a Windows .NET Framework C# compiler, referencing System.Windows.Forms, targeting a Windows GUI application and using icon.ico. Keep `/codepage:65001` so the copyright symbol stays valid. For example, from a developer command prompt:

```text
csc /target:winexe /codepage:65001 /reference:System.Windows.Forms.dll /win32icon:icon.ico /out:Voxora.exe Launcher.cs
```

The launcher assembly attributes set the Voxora product name, SaruTeki company and copyright, description and the `X.Y.Z.0` file and product versions in the Voxora.exe file properties. Keep them aligned with `Installer.cs` so the application and the setup show the same product information.

## Uninstaller (1.6.1+)

`Uninstaller.cs` is the standalone uninstaller shipped as `Uninstall.exe` in the application payload and in update packages. Compile it with `icon.ico`, references to System.Windows.Forms, System.Drawing and Microsoft.CSharp, targeting a Windows GUI application and using `/codepage:65001`: 

```text
csc /target:winexe /codepage:65001 /win32icon:icon.ico /out:Uninstall.exe /reference:System.Windows.Forms.dll /reference:System.Drawing.dll /reference:Microsoft.CSharp.dll Uninstaller.cs
```

The installer, the updater and the app use `Uninstall.exe` for a clean uninstall: Voxora closes first, the uninstaller waits for its files to be released, removes the application folders, its shortcuts and its registry entry (`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Voxora`), then keeps or deletes the data folder according to the user's choice (`--mode keep` or `--mode purge`). It refuses protected folders such as the user profile. The acceptance flags `--app-root`, `--install-root`, `--data-dir`, `--language`, `--wait-pid`, `--silent`, `--result`, `--registry-app`, `--shortcut-programs` and `--shortcut-desktop` allow tests on a fake installation.

Before distributing, remove settings.json, profiles.json, caches, locks, logs and exported transcripts. Retain the Python package license notices and model metadata. Validate both audio channels, separate exports, and archive integrity. Publish application and model archives separately, each below 2 GiB.

## Online setup bootstrapper (1.5+)

`Installer.cs` is a Windows .NET Framework GUI bootstrapper. Compile it with the Voxora icon (`icon.ico`) and references to System.Windows.Forms, System.Drawing, System.Net.Http, System.IO.Compression, System.IO.Compression.FileSystem and Microsoft.CSharp. Keep `/codepage:65001` so the French, German and Spanish interface text keeps its accents. For example:

```text
csc /target:winexe /codepage:65001 /win32icon:icon.ico /out:Voxora-1.5.3-Setup.exe /reference:System.Windows.Forms.dll /reference:System.Drawing.dll /reference:System.Net.Http.dll /reference:System.IO.Compression.dll /reference:System.IO.Compression.FileSystem.dll /reference:Microsoft.CSharp.dll Installer.cs
```

The icon is embedded in the setup executable and appears in Explorer, the title bar and the taskbar. The assembly attributes set the Voxora product name, version and copyright in the file properties. Add `/define:TEST` for a test build. Build the runtime-only ZIP first, set its SHA-256 in `PayloadHash`, and use the matching Release URL in `PayloadUrl` before compiling. Do not include Installer.cs inside that payload (this avoids a circular hash). The compiled setup verifies the full payload before installation. It verifies Microsoft's Authenticode signature on the official WebView2 bootstrapper before running it if required. The application stores installed settings/models separately in LocalAppData/Voxora.

### Offline setup file

Append the runtime ZIP directly to the compiled setup to install without network. Then append a 56-byte footer: the ASCII magic `VOXORAP1`, the 64-bit payload offset, the 64-bit payload length, and the raw SHA-256 of the ZIP. The setup reads this footer, verifies the hash against `PayloadHash`, then streams and extracts the ZIP directly from the setup file. Set `PayloadHash` to the ZIP hash before compiling the setup. Keep `PayloadUrl` for an online fallback. The ZIP root must contain the `Voxora` folder with `Voxora.exe` and `python/python.exe`. A TEST build supports `--payload-test <setup.exe> <workdir>`, `--install-test <setup.exe> <root>` and `--update-test <setup.exe> <root>` to verify the payload, install into a temporary root, then update that installation in place without shortcuts or registry changes. The update test checks that only application files are replaced and that the Python runtime and data location are preserved. An in-place update is used only when the installed Python runtime matches the setup payload; otherwise the setup falls back to a full install and keeps settings and models. A setup older than the installed version refuses to downgrade it.

### Rebuilding the setup

`build_setup.py` automates the offline setup build. It needs Python 3 and the .NET Framework 4.x C# compiler (`csc.exe`). It performs these steps:

- Reads the runtime payload from an existing offline setup (`--from-setup`) or a runtime-only ZIP (`--payload-zip`).
- Syncs repository files into `Voxora/`: top-level `.py`, `.js`, `.css`, `.html`, `.md`, `.txt`, `.cmd`, `.vbs`, `.cs`, `LICENSE`, `icon.ico`, plus `assets/`, `docs/` and `vendor/` (the bundled Piper voice engine). Existing files are replaced and missing supported files are added. `Installer.cs`, `build_setup.py`, personal files and logs are not copied.
- Writes the payload and computes its SHA-256.
- Updates `Installer.cs`: `PayloadHash`, `Version`, `PayloadUrl`, `AssemblyVersion` and `AssemblyFileVersion`. With `--version X.Y.Z` it also updates `AssemblyVersion` and `AssemblyFileVersion` in `Launcher.cs` and `Uninstaller.cs`; when `Launcher.cs` differs from the payload copy, it recompiles `Voxora.exe` with `icon.ico` and the product metadata and embeds it in the payload; when `Uninstaller.cs` differs from the payload copy, it recompiles `Uninstall.exe` with `icon.ico` and embeds it in the payload.
- Compiles the stub with `icon.ico` and `/codepage:65001`, appends the payload and `VOXORAP1` footer, and checks the footer.
- Compares the Python runtime in the source payload and the new payload (file names, sizes and CRC). When it is unchanged, stages `Voxora-<version>-Update.zip` (application files only, without `python/`, `data-location.txt` or `INSTALLATION-INFO.txt`, and with `Uninstall.exe`) and `Voxora-<version>-Update.json` (`version`, `asset`, `sha256`, `requires_full_setup`). When the runtime changes, the update package is skipped and the full setup must be published. Attach both update files to the GitHub release so the app can update itself.
- Stages `Voxora-<version>-Setup.exe`, `Voxora-<version>-SHA256.txt` and a copy of `RELEASE_NOTES.md` in `--output-dir` (default `dist/`).
- Replaces `Installer.cs`, `Launcher.cs`, `Uninstaller.cs` and the output files only after the build and optional install test succeed.

The script checks the compiler, version, `RELEASE_NOTES.md` (it must mention the requested version), product metadata parity (`AssemblyProduct`, `AssemblyCompany`, `AssemblyCopyright`) between `Launcher.cs`, `Uninstaller.cs` and `Installer.cs`, the assembly versions of `Launcher.cs` and `Uninstaller.cs` against the requested version, and the test folder before rewriting the payload. The payload and the update package must contain `Voxora/Uninstall.exe`; the install and update tests check that it is present. It also verifies that both assembly versions match the requested version before compiling. On failure, the repository and existing output files are left unchanged.

Rebuild 1.5.3 from the payload of an existing setup:

```text
python build_setup.py --from-setup Voxora-1.5.3-Setup.exe
```

Prepare the next version. Update the version in the documents and in `journal.py` (`VERSION`) first, then pass the new version:

```text
python build_setup.py --from-setup Voxora-1.5.3-Setup.exe --version 1.6.1
```

Use `--payload-zip runtime.zip` when the Python runtime or dependencies change, or when no previous setup is available. The ZIP root must contain `Voxora/Voxora.exe` and `Voxora/python/python.exe`. Add `--test-root C:\vx-test` to compile a TEST stub, run `--install-test` into a short, dedicated folder, then run `--update-test` on that installation. The test folder must be new or empty, and must not overlap the repository, the output folder, the source folder or the user profile; it is replaced by the test installation. Add `--keep-work` to keep the temporary stub and payload.

When the inputs are unchanged, the payload hash stays the same. The .NET Framework compiler stamps each build, so the final setup SHA-256 can change between builds. Publish the `Voxora-<version>-SHA256.txt` file written by the script.
