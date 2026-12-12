<h1 align="center">Ampl - Local Music Player and Streamer for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Ampl - local music player, streaming integration, Windows audio player, library manager</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ampl on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Windows Installer</h2>

<p align="center">
  <a href="https://ann4227.github.io/ampl/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ampl

Ampl is a desktop music player for Windows that combines local library playback with streaming service access in a single application window. It is developed by the Ampl project and targets listeners who keep both downloaded files and online catalogs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 1903) | Windows 11 (64-bit, 22H2 or later) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz |
| RAM | 4 GB | 8 GB |
| Network | 5 Mbps for streaming playback | 25 Mbps for lossless streaming |
| Storage | 300 MB for application files | 2 GB free for cache and artwork |
| Library | Up to 25,000 local tracks | 100,000+ local tracks indexed |

## Recipes

### Recipe 1: Add a local music folder to the library

Point Ampl at a folder of audio files so it indexes and shows them in the library view.

1. Open **File > Add Music Folder** from the menu bar.
2. In the folder picker, select the root directory that holds your albums, then click **Select Folder**.
3. Confirm the file types you want scanned (MP3, FLAC, M4A, WAV) in the scan dialog and click **Start Scan**.
4. Wait for the progress bar in the status strip to finish, then open the **Library** view to verify tracks.

**Gotcha:** Files inside hidden subfolders are skipped unless you enable **Include hidden folders** in the scan dialog.

### Recipe 2: Connect a streaming service account
​
Link a service so its catalog appears next to your local tracks.

1. Open **Settings > Services**.
2. Click **Connect** beside the service name.
3. Complete sign-in in the browser window that opens, then return to Ampl.
4. Choose whether streamed tracks appear in search results only or also in the sidebar, then click **Save**.

**Gotcha:** The browser sign-in must complete in the same Windows user session, or the callback token is rejected.

### Recipe 3: Build and save a playlist

Create a playlist that mixes local files and streamed tracks.

1. Right-click any track and choose **Add to Playlist > New Playlist**.
2. Type a name in the playlist field and press Enter.
3. Drag more tracks from the **Library** or **Streaming** view onto the playlist entry in the sidebar.
4. Right-click the playlist and select **Export as M3U** to save a copy.

**Gotcha:** Streamed tracks in an exported M3U store a service URI, so the file only plays back inside Ampl with that service connected.

### Recipe 4: Import an existing M3U or PLS playlist

Bring in playlists from another player without retagging anything.

1. Open **File > Import Playlist**.
2. Set the file type filter to **M3U / M3U8 / PLS** and select the file.
3. If prompted about missing paths, use the **Relink** option to point to the new root folder.
4. Click **Import** and check the new playlist in the sidebar.

**Gotcha:** Playlists with absolute paths from another drive letter will fail to resolve until you relink the folder.

### Recipe 5: Enable exclusive output for bit-perfect playback

Send audio straight to your DAC without Windows mixing.

1. Open **Settings > Audio**.
2. Under **Output Device**, select your DAC or sound card.
3. Turn on **Exclusive Mode** and set the sample rate policy to **Follow source**.
4. Click **Test Tone** to confirm the device accepts the change, then close settings.

**Gotcha:** Exclusive mode locks the device, so other applications will get no audio until you stop playback or turn the option off.

### Recipe 6: Set up auto-import for a watched folder

Have Ampl pick up new downloads without a manual rescan.

1. Open **Settings > Library**.
2. Click **Add Watched Folder** and choose your downloads directory.
3. Enable **Scan on startup** and **Watch for changes**.
4. Click **Apply**, then drop a test file into the folder to confirm it appears.

**Gotcha:** Watched folders on network shares may miss change events, so pair them with **Scan on startup** instead of relying on the watcher alone.

## FAQ

### Can Ampl play FLAC and other lossless formats without conversion?

Yes. Ampl decodes FLAC, ALAC, WAV, and AIFF natively, and output is passed to the selected device without resampling when Follow source is enabled.

### Where does Ampl store its library database and playlists?
​
The library index, playlists, and settings live in the Ampl data folder under your Windows user profile. You can back up that folder or relocate it from **Settings > Library**.

### Does Ampl work with network drives and NAS libraries?

Yes, mapped drives and UNC paths can be added as music folders. Indexing is slower over the network, and the change watcher may not fire on some NAS shares.

### Can I control playback with media keys and the Windows overlay?

Yes. Media keys, the Windows media overlay, and taskbar playback controls are supported and can be toggled in **Settings > General**.

## Notes

Ampl is a third-party application and is not affiliated with Microsoft or any streaming service named in this document. Windows is a trademark of Microsoft Corporation. Service names and logos belong to their respective owners.

<!-- m:03d6e80e17 -->
