<p align="center">
  <img src="assets/readme/hero.svg" alt="Solara Launcher — clean, fast Minecraft Java launcher for Windows" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/Solara-Inc-Development/solara-launcher/actions/workflows/windows-check.yml">
    <img src="https://github.com/Solara-Inc-Development/solara-launcher/actions/workflows/windows-check.yml/badge.svg" alt="Windows source checks" />
  </a>
  <a href="https://github.com/Solara-Inc-Development/solara-launcher/releases/latest">
    <img src="https://img.shields.io/badge/preview-V--0.0.83-0ea5e9?style=for-the-badge&logo=windows&logoColor=white&labelColor=090d16" alt="Latest testing preview" />
  </a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-1e293b?style=for-the-badge&labelColor=090d16" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/stack-Vue%203%20%C2%B7%20Tauri%202%20%C2%B7%20Rust-1e293b?style=for-the-badge&labelColor=090d16" alt="Vue 3 · Tauri 2 · Rust" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-GPL--3.0-f59e0b?style=for-the-badge&labelColor=090d16" alt="GPL 3.0 License" />
  </a>
</p>

<p align="center">
  <a href="#why-we-built-solara"><strong>Why Solara</strong></a> &nbsp;·&nbsp;
  <a href="#whats-inside"><strong>What's inside</strong></a> &nbsp;·&nbsp;
  <a href="#download"><strong>Download</strong></a> &nbsp;·&nbsp;
  <a href="#run-it-yourself"><strong>Build from source</strong></a> &nbsp;·&nbsp;
  <a href="#privacy--accounts"><strong>Privacy</strong></a> &nbsp;·&nbsp;
  <a href="https://app.solara-inc.in"><strong>Website</strong></a>
</p>

<p align="center">
  <img src="assets/readme/divider.svg" alt="" width="100%" />
</p>

## Why we built Solara

Most Minecraft launchers either feel stuck in 2014 or pack the screen with ads, sidebars, and toggles nobody ever touches. We just wanted a launcher that opens fast, looks genuinely clean on an OLED monitor (or a bright desk setup), lets you browse modpacks and manage your skins without fighting the UI, and stays out of your way when you just want to play.

So we're building **Solara Launcher** — Windows-first, lightweight, zero ads, and updated straight from GitHub Releases with cryptographic verification.

<p align="center">
  <img src="public/screenshots/dashboard.png" alt="Solara Launcher OLED Home Screen with floating logo, welcome hero, and interactive 3D Minecraft character" width="100%" />
</p>

<p align="center"><sub>Real Solara Launcher UI in OLED True Black mode (captured from the desktop build with native IPC mocked).</sub></p>

<p align="center">
  <img src="assets/readme/divider.svg" alt="" width="100%" />
</p>

## Look inside the launcher

<table>
  <tr>
    <td width="50%" valign="top">
      <p align="center">
        <img src="public/screenshots/downloads-white.png" alt="Solara Launcher White Theme with Solara Downloads drawer open" width="100%" />
      </p>
      <p align="center"><strong>White Theme &amp; Solara Downloads</strong><br /><sub>Crisp daylight look with live Active &amp; History transfer tracking.</sub></p>
    </td>
    <td width="50%" valign="top">
      <p align="center">
        <img src="public/screenshots/settings-theme.png" alt="Solara Settings Theme selector with custom OLED and White previews" width="100%" />
      </p>
      <p align="center"><strong>Solara Settings &amp; Theme Switcher</strong><br /><sub>Switch between OLED True Black and White Clean Daylight.</sub></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <p align="center">
        <img src="public/screenshots/settings-resources.png" alt="Solara Settings Resources page showing Content Storage and App Directory cards" width="100%" />
      </p>
      <p align="center"><strong>Resources &amp; Storage Control</strong><br /><sub>Clear visual breakdown of storage usage, cache limits, and app directory.</sub></p>
    </td>
    <td width="50%" valign="top">
      <p align="center">
        <img src="public/screenshots/library.png" alt="Solara Launcher Library screen" width="100%" />
      </p>
      <p align="center"><strong>Isolated Instance Library</strong><br /><sub>Every Minecraft profile stays neatly separated in its own folder.</sub></p>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/readme/divider.svg" alt="" width="100%" />
</p>

## What's inside

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Clean Home &amp; Library</h3>
      <p>
        Open straight into a distraction-free welcome hero with your live 3D Minecraft character, quick news &amp; update cards, and a dedicated <strong>Library</strong> tab where every instance lives in its own isolated folder.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>Interactive 3D Skin Studio</h3>
      <p>
        Drag and drop your <code>.png</code> skins, switch between Classic (4px) and Slim (3px) models, equip capes, and test 6 live poses right on the stage (Wave, Sit, Jump, Stretch, Look, and Salute).
      </p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>ModPackInstaller &amp; Loaders</h3>
      <p>
        Vanilla, Fabric, Quilt, Forge, and NeoForge all work out of the box with automatic Java runtime installs, per-instance screenshots, and a clean inline sidebar when browsing modpacks.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>Solara Downloads &amp; Auto-Updates</h3>
      <p>
        Watch Java runtimes, modpacks, and files install live in our custom <strong>Solara Downloads</strong> tray (with separate Active &amp; History tabs). New launcher releases download quietly in the background and install cleanly on your next launch.
      </p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Two Themes, Zero Bloat</h3>
      <p>
        Pick between true pitch-black <strong>OLED</strong> or clean daylight <strong>White</strong> in Settings → Theme. No confusing settings mazes, no ads, and no OS window-frame clutter.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>Real Accounts Only</h3>
      <p>
        Sign in directly with Microsoft using official OAuth + PKCE. Tokens stay in Windows Credential Manager on your own PC — never sent to Solara servers. No cracked accounts.
      </p>
    </td>
  </tr>
</table>

> [!NOTE]
> **Being upfront about the engine:** Right now, Solara still uses a Modrinth/Theseus-derived local engine under the hood while we work toward our own independent core. We keep all required upstream notices and licences intact in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

<p align="center">
  <img src="assets/readme/divider.svg" alt="" width="100%" />
</p>

## Download

**Testing preview V-0.0.83 available.** Fixed Modrinth v3 modpack loading, redesigned ModPackInstaller with rich cover-banner cards (Modrinth + CurseForge switcher, Grid/List toggle, Solara Combobox filters), redesigned Create Instance modal (side-by-side setup cards, visual 5-column loader grid), and introduced **Solara Icon Studio** with 30 online MIT Microsoft Fluent 3D icons, Monogram Badge generator, Framed Upload, dual custom color pickers, patterns, and HUD/ring/border frames.

The installer and app are always just **`solaralauncher.exe`** — no version junk in the filename. Install it once and let the built-in Minisign updater handle the rest whenever your games and downloads are idle.

- **GitHub Release:** [Solara Launcher V-0.0.83 (Latest)](https://github.com/Solara-Inc-Development/solara-launcher/releases/latest)
- **Installer (15.87 MB):** [GitHub Download](https://github.com/Solara-Inc-Development/solara-launcher/releases/download/V-0.0.83/solaralauncher.exe) · [Portal Mirror](https://app.solara-inc.in/builds/V-0.0.83/solaralauncher.exe)
- **Signature (Minisign):** [`solaralauncher.exe.sig`](https://github.com/Solara-Inc-Development/solara-launcher/releases/download/V-0.0.83/solaralauncher.exe.sig)
- **Exact Source Archive:** [`source.zip`](https://github.com/Solara-Inc-Development/solara-launcher/releases/download/V-0.0.83/source.zip)
- **SHA-256:** `548155a5add77c65fad40d11d0bc41edbfeebc145dcd787ba9c47b3a2e7ad2de`

| Area | Status | Notes |
| :--- | :--- | :--- |
| **Executable** | `solaralauncher.exe` | Clean single filename for both installer & app |
| **Platform** | Windows 10 / 11 (x64) | Native CI compile & tests pass; real-device acceptance in progress |
| **Latest Preview** | `V-0.0.83` live | Privately signed with our persistent Minisign updater key |
| **Loaders** | Vanilla, Fabric, Quilt, Forge, NeoForge | Official manifests + automatic Java runtime setup |
| **Auto-Updates** | GitHub Releases CDN | Minisign-verified `latest.json` + silent background downloads |
| **Website** | [app.solara-inc.in](https://app.solara-inc.in) | Official launcher site & download portal |

> Heads up: this is still a **testing preview**. Automated Windows builds, checksums, and updater signatures are verified, while full real-PC acceptance testing (fresh install, Microsoft sign-in, gameplay, and live upgrade/relaunch) is still being wrapped up. You need an official Minecraft Java Edition account to play.
>
> Spot a bug or something that feels off? Open an issue or reach out — even tiny UI nitpicks help a ton.

<p align="center">
  <img src="assets/readme/divider.svg" alt="" width="100%" />
</p>

## Run it yourself

Frontend is **Vue 3 + TypeScript + Tailwind**, desktop shell & core are **Tauri 2 + Rust**.

### Quick browser preview

```sh
pnpm install --frozen-lockfile
npm run web:dev
```

| Target | Local URL | What it runs |
| :--- | :--- | :--- |
| **Launcher website** | `http://127.0.0.1:1420/` | Main landing page & release portal |
| **Desktop UI** | `http://127.0.0.1:1420/` via `pnpm --filter @modrinth/app-frontend dev --host 127.0.0.1` | Desktop frontend (run one dev server on port `1420` at a time) |

### Run checks & production builds

```sh
npm test
npm run check
npm run build:verify
pnpm --filter @modrinth/app-frontend build
```

<details>
<summary><strong>Native Rust tests &amp; extra docs</strong></summary>

<br />

Run the Rust core & desktop updater unit tests:

```sh
cargo test -p theseus --lib --locked
cargo test -p theseus_gui --bin solaralauncher --locked
```

And if you want the deeper guides:
- **[Build &amp; release guide](docs/BUILD-RELEASE.md)** — Windows packaging, signing, and release flow
- **[Authentication setup](docs/AUTH-SETUP.md)** — Microsoft OAuth client setup
- **[API reference](docs/API.md)** — Public launcher API endpoints & schemas
- **[Design notes](docs/DESIGN.md)** — UI, theming, and interaction choices

</details>

<p align="center">
  <img src="assets/readme/divider.svg" alt="" width="100%" />
</p>

## Privacy &amp; accounts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Stays strictly on your PC</h3>
      <ul>
        <li>Your Minecraft worlds, saves, mods, screenshots, and logs</li>
        <li>Instance folders and Java memory/launch settings</li>
        <li>Microsoft login tokens (saved in Windows Credential Manager — never sent to Solara)</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Fetched from Solara (<code>api.solara-inc.in</code>)</h3>
      <ul>
        <li>Public release metadata and version changelogs</li>
        <li>Website status and download mirrors</li>
        <li>No tracking telemetry, no ads, and no Solara account required to play</li>
      </ul>
    </td>
  </tr>
</table>

The private backend lives outside this repository; this repo holds the public desktop app and website source.

<br />

<p align="center">
  <a href="https://app.solara-inc.in">Website</a> &nbsp;·&nbsp;
  <a href="https://www.solara-inc.in/contact">Support</a> &nbsp;·&nbsp;
  <a href="CHANGELOG.md">Changelog</a> &nbsp;·&nbsp;
  <a href="LICENSE">GPL-3.0 License</a> &nbsp;·&nbsp;
  <a href="THIRD_PARTY_NOTICES.md">Third-Party Notices</a>
</p>

<p align="center">
  <img src="assets/readme/footer.svg" alt="Make it your world — Solara Launcher" width="100%" />
</p>

<p align="center">
  <sub>Public source licensed under GPL-3.0-only. All third-party notices are bundled in the app. Not affiliated with Mojang AB or Microsoft.</sub>
</p>

### Solara Rust playtest on Windows x64

In the Windows x64 **Alpha** build, open **Create Instance → Minecraft Rust** and choose **Download**. The launcher verifies the client and local server from the pinned v0.1.4 release. Sign in to Minecraft Java and choose **Play** from the same card. Existing Rust installs and saves are picked up automatically.

The native client keeps its worlds under `%LOCALAPPDATA%\in.solara.launcher\solara-core\native-worlds\worlds`. Your Java installations remain separate. A damaged binary makes the download action available again. Close the game before switching channels.
