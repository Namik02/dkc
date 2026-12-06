# Icons

The full icon set in this folder (including `icon.ico` for Windows and
`icon.icns` for macOS) was generated during Phase 7 (commercial
packaging) by running:

```
npm run tauri icon src-tauri/icons/source/icon-1024.png
```

against `source/icon-1024.png`, a 1024x1024 PNG rendered from
`source/icon-source.svg` — an original design (a rounded dark square
holding an abstract "D"/circuit monogram in the app's own accent-blue
gradient). It references no third-party marks, characters, or brand
elements. Both source files are kept here so the icon set can be
regenerated (e.g. after a redesign) without hand-editing every derived
size.

The `Square*Logo.png` and `StoreLogo.png` files are the Windows
Store/MSIX tile set that `tauri icon` generates by default. DyNamik's
current bundle targets are `msi` and `nsis` only, so they aren't
consumed by the build yet, but are kept in case an MSIX/Store target is
added later rather than regenerated from scratch.

This replaces the Phase 1-6 placeholder set (a plain rounded square with
no real artwork), which is why `git diff` shows the `.png` files here as
changed, not just added.
