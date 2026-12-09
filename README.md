# SnapHost

**English** | [한국어](README.ko.md)

**A free hosts file manager for macOS.** Save hosts settings for development, staging and local environments as profiles,
and switch `/etc/hosts` with a single toggle. **Local domains with a port**, like `127.0.0.1:3000 web.myapp.dev`,
are routed by the built-in proxy, and they work over **`https://`** too.

- **Free**: Every feature, with no payment, sign-up or ads. Open source under the [MIT License](LICENSE).
- **Fast**: Built with a Rust engine and the native macOS WebKit (not Electron); the installer is about 3 MB. Grant permission once and switching never asks for a password again.
- **Safe**: All data stays on your Mac. The original hosts file is backed up on first launch, and you can restore it in one click at any time.

![SnapHost main window](docs/screenshots/main.png)

> Requirements: Apple Silicon (M1 or later) Mac

---

## Features

| Feature | Description |
| --- | --- |
| Profile switching | Store hosts settings per profile and turn them on and off with a toggle. Changes are written to `/etc/hosts` immediately and the DNS cache is flushed. |
| Combined / single switch mode | Turn on several profiles at once and merge them (default), or allow only one at a time. The macOS Default (Base) profile is always kept. |
| Port mapping | Write a port, like `127.0.0.1:3000  web.myapp.dev`, and `http://web.myapp.dev` in your browser goes straight to the server on port 3000. |
| Local HTTPS | One toggle also serves port-mapped domains at `https://web.myapp.dev`. SnapHost creates the certificate and registers it in your keychain. |
| Port status | The bottom of the editor shows the proxy and HTTPS ports and each mapped domain, with a blue dot when the local server responds and an orange dot when it is down. |
| hosts editor | Line numbers, live syntax checks, `⌘/` to toggle comments, `⌘S` to save and apply. Enter an IP, domain and note in the top bar to add a correctly formatted line. |
| Merged preview | See and copy the exact content that will be written to `/etc/hosts`. |
| Menu bar | Closing the window keeps SnapHost in the menu bar (⚡), where you can switch profiles and flush the DNS cache without opening the editor. |
| Restore original | Go back to the hosts file backed up on first launch in one step. |
| Auto update | Checks GitHub Releases for a new version on launch and installs it from inside the app. |
| Dark mode | Follows the macOS appearance setting. |
| English / Korean | Follows the macOS language setting, and you can change it in the app. |

![Merged hosts preview](docs/screenshots/merged-preview.png)

---

## Installation

1. Download `SnapHost_x.x.x_aarch64.dmg` from the [Releases](https://github.com/kwakchangkyoung/snaphost/releases/latest) page.
2. Open the dmg and drag `SnapHost.app` into the `Applications` folder.
3. Launch it.

### If macOS says the app is damaged or from an unidentified developer

The current builds are not signed with an Apple Developer certificate, so macOS may block the first launch.
Allow it once in either of these ways and it will open normally afterwards.

- Run in Terminal:
  ```bash
  xattr -cr /Applications/SnapHost.app
  ```
- Or click **Open Anyway** at the bottom of `System Settings > Privacy & Security`.

---

## Usage

### 1. Grant instant switching permission (once)

If the bottom of the sidebar shows **hosts write access needed**, click **Grant** and enter your macOS administrator password.
It then changes to **Instant switching (0ms) on**, and switching profiles no longer asks for a password.

> SnapHost works without this permission too. In that case macOS asks for your password every time hosts changes.

### 2. Turn profiles on and off

- Turn on the toggle to the right of a profile in the sidebar and it is applied to the system immediately.
- You can switch the same way from the ⚡ menu bar icon.
- With **Single switch mode** on, turning on one profile turns off the others (except Base).

On first launch, three profiles are ready:

| Profile | Content |
| --- | --- |
| macOS Default (Base) | The default macOS entries (`localhost` and so on). It cannot be deleted and is always included. |
| Previous hosts (Imported) | Your `/etc/hosts` from before installation, imported so you don't lose existing settings. |
| Local development (Sample) | Examples of plain mappings and port mappings |

### 3. Create and edit profiles

1. Click **New profile** next to **Host profiles** in the sidebar and enter a name.
2. Write entries in hosts format in the editor on the right. You can also fill in `Target IP[:port]`, `Local domain` and `Note` in the top bar and click **Add line**.
3. Click **Save & apply** (`⌘S`) to save and apply to the system at the same time.

| Shortcut | Action |
| --- | --- |
| `⌘S` | Save & apply |
| `⌘/` | Toggle comment on the selected lines |

Click the title to rename a profile. If you try to switch to another profile with unsaved changes, SnapHost asks first.
Lines with syntax errors are reported by line number at the bottom of the editor, and they are written to the system hosts file as comments so they can't break other settings.

### 4. Local domains with a port

```text
# Plain hosts syntax
127.0.0.1       local.myapp.dev

# SnapHost port mapping
127.0.0.1:3000  web.myapp.dev    # Next.js
127.0.0.1:8080  api.myapp.dev    # API server
```

- Lines with a port are written to `/etc/hosts` as `127.0.0.1 web.myapp.dev`,
  and the SnapHost built-in proxy (port 80) forwards each request to the right port based on its domain.
- Open `http://web.myapp.dev` in your browser. WebSocket traffic is passed through, so Vite and Next.js HMR keep working.
- If another program is using port 80, the proxy opens on port `8880`. Use `http://web.myapp.dev:8880` in that case.
  The `proxy :80` chip at the bottom of the editor shows the current port.

### 5. Use HTTPS

Turn on **Local HTTPS** in the sidebar to reach port-mapped domains over `https://` as well.

1. The first time, SnapHost creates a certificate authority for this Mac only (**SnapHost Local CA**) and registers it in your login keychain.
   macOS asks for your password once.
2. When you open `https://web.myapp.dev`, SnapHost accepts the connection on port 443 with a certificate for that domain
   and forwards it to the mapped port (for example 3000). You don't need to create a certificate per domain.
3. `HTTPS :443` with a blue dot at the bottom of the editor means it is working. A gray dot means the certificate is not trusted in the keychain;
   turn the toggle off and on again.

- `http://` and `https://` both work at the same time. Keep running your dev server over plain HTTP.
- WebSocket (`wss://`) is passed through, so HMR keeps working.
- If another program is using port 443, HTTPS opens on port `8443`. Use `https://web.myapp.dev:8443` in that case.
- Certificates are only issued for domains that have a port mapping.
- Turning the toggle off stops HTTPS and deletes the keychain entry and the certificate files.
- Works in browsers that use the macOS keychain, such as Chrome and Safari. Firefox uses its own certificate store, so the CA must be added there separately.

> **Mapping a real production domain locally:** If you have visited the real site (for example `https://dream.example.com`) before,
> your browser remembers its HSTS policy and switches `http://` to `https://` even when you type `http://`.
> With Local HTTPS on, this just works; with it off, the connection is refused.
> Turn on Local HTTPS, or delete the domain under **Delete domain security policies** at `chrome://net-internals/#hsts` in Chrome.

### 6. Change the language

By default SnapHost follows the macOS language setting: Korean if your system language is Korean, English otherwise.
Pick **System** / **한국어** / **English** from the **Language** menu in the sidebar, and the window and the menu bar menu switch immediately.

- Your choice is saved and kept the next time you launch the app.
- Existing profile names and content are not changed. Only the sample profiles created on first launch use the language at that time.

### 7. Undo when something goes wrong

Click **Restore original backup** at the bottom of the sidebar to go back to the `/etc/hosts` backed up when SnapHost first launched.
You can also flush just the cache with **Flush DNS Cache** in the menu bar.

![Dark mode](docs/screenshots/dark-mode.png)

---

## Security and privacy

- **Everything stays on your Mac.** No accounts, servers or usage analytics. The only outgoing requests are checks for and downloads of new versions from GitHub Releases.
- **The proxy is not exposed to the network.** The built-in proxy (HTTP and HTTPS) only serves connections from your own computer (`127.0.0.1`, `::1`) and drops connections from other devices on the network.
  macOS requires binding to all addresses to open ports 80 and 443 without administrator rights, so the ports may look open, but they don't answer requests from elsewhere.
- **No passwords are stored.** When administrator rights are needed, SnapHost uses the standard macOS authentication dialog and never sees or stores your password.
- **Your original is preserved.** The original hosts file is backed up on first launch and its content is imported as a profile, so nothing is lost.
- **Written in Rust.** hosts parsing and the proxy run in a memory-safe language.
- **Open source.** You can check exactly what the app does in this repository.

### Local HTTPS certificate

When you turn on Local HTTPS, SnapHost creates a certificate authority (CA) used only on this Mac and trusts it in your login keychain **for SSL only**.

- The CA private key is stored in the data folder below with owner-only permissions (`600`) and never leaves your Mac.
- The CA cannot create intermediate CAs, and domain certificates are generated in memory when needed (valid for one year).
- If the private key leaked, it could be used to create certificates that impersonate other sites in this Mac's browsers. Treat it with the same care as other local certificate tools such as mkcert.
- Turn **Local HTTPS** off when you don't need it. The keychain entry and certificate files are deleted.

### What instant switching permission changes

**Grant** changes the owner of `/etc/hosts` to the current user and sets its permissions to `664`
(`chown <user>:staff`, `chmod 664`), so the file can be written afterwards without a password.
Only this one file is affected, but it also means other programs on the same Mac can modify the hosts file.
To revert, run in Terminal:

```bash
sudo chown root:wheel /etc/hosts && sudo chmod 644 /etc/hosts
```

---

## Data location and removal

| Item | Location |
| --- | --- |
| Profiles and settings | `~/Library/Application Support/com.snaphost.app/profiles.json` |
| Original hosts backup | `~/Library/Application Support/com.snaphost.app/original_hosts.bak` |
| Local HTTPS certificate | `~/Library/Application Support/com.snaphost.app/ca/` (created only when Local HTTPS is on) |

To remove the app completely:

1. Click **Restore original backup** in the app to restore your hosts file.
2. If you turned on Local HTTPS, turn it off to delete the certificate from the keychain.
   To delete it without the app, run `security delete-certificate -t -c "SnapHost Local CA"` in Terminal.
3. Quit the app from the menu bar ⚡ > **Quit SnapHost**.
4. Delete `/Applications/SnapHost.app` and the `com.snaphost.app` folder above.
5. If you granted instant switching permission, revert it with the `chown`/`chmod` command above.

---

## Building from source

Requires Rust 1.88 or later (stable, edition 2024).

```bash
git clone https://github.com/kwakchangkyoung/snaphost.git
cd snaphost

# Core engine tests
cargo test -p snaphost-core

# Run the app
cargo run -p snaphost-app
```

| Path | Content |
| --- | --- |
| `crates/snaphost-core` | hosts parser, profile merging, system apply and backup, local proxy (HTTP and HTTPS), local certificates, update checks, backend messages in Korean and English |
| `src-tauri` | Tauri v2 app shell, menu bar, commands |
| `ui` | Editor UI (HTML/CSS/JS), Korean and English strings (`ui/i18n.js`) |

Pushing a `v*` tag makes GitHub Actions build the `.app` and `.dmg` and attach them to a release.

---

## License

[MIT](LICENSE)
