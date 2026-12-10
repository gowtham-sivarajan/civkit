# CivKit Python for Xcode

> **Provenance:** last edited 2026-12-10 23:00 IST by Google Gemini (runtime model ID unavailable).

This source package contains a macOS app that embeds a native XcodeKit Source
Editor extension. It requires Xcode on macOS 13 or later. Install the CivKit
wheel in the local Python environment where you run your scripts.

The released universal [macOS desktop alpha](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md) includes the source archive
(and `dist/python-editors/CivKit-Xcode-source.zip` was refreshed locally on 2026-12-10).
In CivKit Desktop, open **Apps → Python → Xcode setup & install** to save a copy. The extension requires
a signed Xcode build on macOS hardware and its in-host check remains pending.

1. Open `CivKitEditor.xcodeproj` in Xcode. In **Signing & Capabilities**,
   select your development team for both targets. Use an available bundle ID
   for the app and a child bundle ID for the extension if signing requires it.
2. Build and run the **CivKitEditor** app target. Enable **CivKit** under
   **Xcode Source Editor** in macOS System Settings. Restart Xcode if the
   command menu is missing.
3. Open a Python file and place the cursor on a top-level line where you want
   the snippet. Choose **Editor → CivKit → Insert CivKit Import**,
   **Insert Earthwork Worksheet**, or **Insert DXF Review**. The snippet is
   inserted above the selected line.
4. Run the script with your CivKit-enabled Python interpreter. The Earthwork
   worksheet should report a total cut of 4,900 m³. For the DXF snippet, replace
   `drawing.dxf` with your file path.

The native extension operates in the source editor. The containing setup app
uses CivKit's theme. The editor keeps its current Xcode theme.
