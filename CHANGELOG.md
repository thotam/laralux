# Changelog

All notable changes to Laralux are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/) and this project adheres to
[Semantic Versioning](https://semver.org/).

## [0.8.7] - 2026-12-02

### Added
- Logs in `~/laralux/log` no longer grow without limit. Every 10 minutes, any
  log over the size limit (100 MB by default) is cut down to its last ~1 MB, so
  recent errors stay readable. Running services and Procfile processes keep
  writing to it without a restart. Turn it off or pick a limit from 50 MB to
  1 GB in Settings.
- Settings > Log files lists every log by size, with a Clear button per file
  and a Clear all that asks for a second click.

## [0.8.6] - 2026-10-22

### Changed
- Every tool's version list in Setup (PHP, Nginx, MariaDB, PostgreSQL, MongoDB,
  Redis/Valkey, Mailpit, mkcert, Composer, Node) now comes from the source the
  binaries are downloaded from, instead of a list fixed at release time. Each
  supported release line shows its 3 newest patches; PHP lists its 4 newest
  minors.
- Only supported lines are offered where the source says which ones are: Node
  follows the official release schedule, MariaDB drops lines past their EOL
  date, MongoDB keeps lines with an Ubuntu 22.04 build for this machine, and
  Composer offers the latest stable plus LTS. Other tools show their 4 newest
  lines. mkcert and Mailpit only list releases built for this architecture.
- Lists are cached for 24 hours. Offline, the built-in list is used; after a
  failed fetch the app waits an hour before trying again. Installed versions
  always stay listed.
- The tool dialog shows "Loading versions…" while the list is fetched.

## [0.8.5] - 2026-09-25

### Fixed
- Composer no longer warns "This development build of Composer is over 60 days
  old". Setup downloaded `getcomposer.org/composer.phar`, which is the dev
  snapshot, not the stable release. It now installs the latest stable release.
- The Composer version list stays current: it combines a built-in offline list
  (2.10.3, 2.9.7, 2.8.12, 2.2.30 LTS) with the stable releases published at
  `getcomposer.org/versions`, refreshed at most once a day.

## [0.8.4] - 2026-08-19

### Fixed
- Uploads larger than 1MB no longer fail with `413 Request Entity Too Large`.
  The generated nginx config never set `client_max_body_size`, so it fell back
  to nginx's 1MB default and rejected any larger upload before it reached PHP —
  even though PHP's `post_max_size` allowed far more. nginx now sets
  `client_max_body_size` in the http block, kept in sync with the configured PHP
  `post_max_size`, so every site and proxy vhost accepts what the app accepts.

## [0.8.3] - 2026-07-25

### Fixed
- Exposing a tool's CLIs to the terminal now asks for the password once instead
  of once per binary. `link_tool`/`unlink_tool` escalated separately for every
  CLI, so toggling Node — which ships 8 (`node/npm/npx/corepack/yarn/yarnpkg/
  pnpm/pnpx`) — prompted up to 8 times. All of a tool's symlinks are now created
  or removed under a single escalation (Node 8→1, PostgreSQL 5→1,
  MongoDB/MariaDB 2→1).

## [0.8.2] - 2026-07-25

### Added
- Node.js now exposes `corepack` and auto-enables `yarn`/`pnpm`. Node static
  builds (up to Node 24) ship corepack, but only `node`/`npm`/`npx` were reaching
  the managed PATH — yarn/pnpm sat off-PATH. Installing Node now runs `corepack
  enable` (offline, once) and exposes `node/npm/npx/corepack/yarn/yarnpkg/pnpm/
  pnpx` at the version root and, when linking is enabled, into `/usr/local/bin`.
  Applies to already-installed Node too (retrofit on next setup). Best-effort:
  Node 25+ (which no longer bundles corepack) degrades cleanly to node/npm/npx.

## [0.8.1] - 2026-07-21

### Fixed
- Stopping a site process now stops the whole process tree, not just the leader.
  Commands that fork children (`npm run dev`, `php artisan serve`, a queue
  worker's job subprocesses) left those children running after the UI reported
  the process stopped. Each managed process now runs in its own process group
  and is signalled as a group on stop, so no descendants are orphaned. This
  applies to managed services too.

## [0.8.0] - 2026-07-21

### Security
- Files placed under a site's `.well-known` directory are no longer executed or
  served as source. The vhost let `.well-known` fall through to the PHP handler,
  so a `.php` dropped there ran. Every site's `.well-known` is now served static
  only, at any path depth (including nested `…/.well-known/…`), while ACME
  challenges and OAuth/OIDC discovery still reach the app. Dotfiles under
  `.well-known` (e.g. `.env`) remain blocked.

### Added
- Services now report `Running` only after their health check passes. Starting
  the stack previously marked a service up the moment its process spawned, so a
  site's `Procfile` worker could start before the database accepted connections
  (the symptom was `queue:work` dying with `Connection refused` on MariaDB).
  Start now waits for readiness (up to 15s, or 60s on a first-run data-dir init)
  and marks a service `Crashed` on timeout instead of falsely reporting it up.
- `Procfile` processes are supervised: a crashed process is restarted with a
  1s/5s/15s/30s backoff and given up on after 5 consecutive failures. Staying up
  30s resets the counter. Restarts ignore the exit code (`queue:work` exits 0 on
  `queue:restart`). A process stopped by hand is never restarted; the site's ⋯ →
  Processes view shows whether a crashed process is still being retried.

### Fixed
- Starting the stack from the tray menu no longer blocks the UI thread while it
  waits for services.

## [0.7.0] - 2026-07-21

### Added
- Reverse-proxy sites can now carry an optional **project folder**, picked in the
  Reverse proxy modal. That folder is what the per-site `Procfile` machinery keys
  on, so a proxy site can finally run its own upstream — declare
  `dev: npm run dev` in the folder's `Procfile` and start/stop it from the site's
  ⋯ menu → **Processes**, exactly like a folder-backed site. The folder never
  becomes a document root; the proxy's nginx vhost is unchanged.
- **Open folder**, **Open terminal** and the project path are now shown for any
  site that has a folder — including a proxy — instead of being hidden for
  proxies outright.

### Changed
- A proxy whose project folder has gone missing is kept in the site list with a
  warning rather than skipped, so a proxy's routing and HTTPS never depend on the
  folder being present. (A linked site still gets skipped, as before.)
- The delete dialog now shows a proxy's project folder and states that it is
  kept. Removing a proxy has never deleted files and still doesn't — only a
  scanned `www/` site offers delete-from-disk.
- The released `.deb` is now built on Ubuntu 22.04 instead of 24.04. Because
  `${shlibs:Depends}` pins the package to the build host's glibc, the 24.04
  build (glibc 2.39) could not be installed on Ubuntu 22.04 (2.35) or Debian 12
  bookworm (2.36); the 22.04 build covers those too.

### Fixed
- `read_procfile` no longer reads a stray `Procfile` from the process's working
  directory when a site's root is empty (`Path::new("").join("Procfile")` is the
  relative path `Procfile`). Proxy sites without a folder carry exactly that
  empty root.

## [0.6.0] - 2026-07-15

### Added
- Public domains — each site can now serve one or more real domains for when an
  upstream server terminates public TLS (e.g. Let's Encrypt) and reverse-proxies
  down to the device running laralux. Add them via the site's row menu →
  **Public domains** (a new modal), with a **public** badge on the site card.
- laralux serves each public domain on **both port 80 and 443** with no
  HTTP→HTTPS redirect. On 443 it uses the site's mkcert certificate, whose SAN
  now covers the public domains, so the upstream can proxy over HTTPS with
  `proxy_ssl_verify off`. Public domains are excluded from the managed
  `/etc/hosts` block. See the README "Public domains" section for the upstream
  nginx snippet and the note about configuring Laravel `TrustProxies`.
- A domain may belong to at most one place across every site's local and public
  lists (enforced in both directions, including within a single site).

## [0.5.0] - 2026-07-01

### Changed
- Packaging is now driven by a single source of truth — `debian/rules`
  (`dpkg-buildpackage`) — and the release workflow builds and publishes the
  `.deb` through it instead of `tauri-action`, so local and CI builds produce
  identical packages. The GUI binary installs to `/usr/bin/laralux-desktop`
  (matching the Cargo binary name), the desktop entry is
  `com.laralux.desktop`, and the hicolor icon is `com.laralux.png`.
- App identifier shortened from `com.laralux.linux` to `com.laralux`; the
  runtime autostart entry, the dev desktop entry
  (`scripts/install-dev-desktop.sh`), and the packaged desktop entry/icon all
  use the `com.laralux` base consistently. Existing stack config under
  `~/laralux` is unaffected; only the WebView cache dir moves to
  `~/.local/share/com.laralux` (the old one can be removed).

## [0.4.3] - 2026-07-01

### Fixed
- No more recurring "Authentication Required" password prompt on nearly every
  boot to write the systemd-resolved drop-in. The CoreDNS port could jitter
  between the canonical port and a higher one: `kill_stale_coredns` only *signals*
  the stale CoreDNS, so the just-killed instance could still hold the port when
  `pick_coredns_port` probed it, bumping onto the next port and baking that value
  into the drop-in — which then differed from the port chosen on the next clean
  boot, triggering a fresh `pkexec` prompt. laralux now waits for the canonical
  port to be released before picking, and prefers the port already recorded in
  the drop-in when the canonical one is genuinely busy, so the drop-in content
  stays stable across restarts and reboots and no longer re-prompts.

## [0.4.2] - 2026-06-30

### Fixed
- Sites no longer lose all CSS/JS (page renders as unstyled HTML): the generated
  nginx `http {}` set `default_type application/octet-stream` but never included
  a `mime.types` map and laralux shipped none, so every static asset was served
  as `application/octet-stream` and browsers refused to apply stylesheets or
  execute ES modules. laralux now writes a `mime.types` file and includes it, so
  `.css` is `text/css`, `.js`/`.mjs` is `application/javascript`, etc.

### Added
- nginx `fastcgi_params` is now the full set PHP-FPM expects (`REDIRECT_STATUS`,
  `REQUEST_SCHEME`, `HTTPS`, `SERVER_PORT`/`SERVER_ADDR`/`REMOTE_PORT`,
  `SERVER_SOFTWARE`, …) plus the httpoxy guard `HTTP_PROXY ""`, so Laravel sees
  the correct scheme/HTTPS without per-site overrides.
- Per-site HTTPS hardening and performance: HTTP/2 (`http2 on;`),
  `ssl_protocols TLSv1.2 TLSv1.3` with a stronger cipher set and SSL session
  cache, gzip, `sendfile`/`tcp_nopush`/`keepalive`, `charset utf-8`,
  `server_tokens off`, dotfile denial (`/\.` except `.well-known`), and a
  long-lived immutable cache for Laravel's hashed `/build/` assets (emitted only
  for sites with an `artisan` marker).

## [0.4.1] - 2026-06-30

### Fixed
- CoreDNS no longer crashes on startup (tray icon stuck red): the bundled local
  resolver bound UDP `127.0.0.1:5353`, which collides with `avahi-daemon`'s
  mDNS listener on `0.0.0.0:5353` (present by default on most desktops), so
  CoreDNS exited immediately with "address already in use" and the whole stack
  showed as crashed. It now binds a dedicated port (15353) and falls back to the
  next free port if that is taken, so a one-off conflict can't crash-loop it.
- `*.dev` HTTPS no longer shows `ERR_CERT_AUTHORITY_INVALID` in Chrome/Chromium
  when the browser is first launched after setup: the mkcert CA could only be
  registered in NSS databases that already existed, so a browser whose
  `~/.pki/nssdb` was created later never trusted the CA. Setup now pre-seeds an
  empty Chromium NSS database (using the bundled `certutil`, still no `apt`) so
  the CA is always installed and the browser reuses it.

## [0.4.0] - 2026-06-30

### Fixed
- Setup no longer ends with "disable system services: pkexec command failed":
  the distro nginx/mariadb/redis systemd units are now disabled individually and
  any that aren't installed are skipped, instead of failing the whole batch (the
  units don't exist on a clean no-apt system, so this previously failed almost
  every time).
- Setup no longer ends with "mkcert -install (system) failed": the mkcert CA is
  now installed into the system trust store under privilege escalation with
  `CAROOT` pinned to the user's CA, instead of running mkcert unprivileged (which
  could not write the system store and had no TTY for its internal `sudo`).

### Changed
- Setup now performs its privileged steps (disable distro services, install the
  mkcert system CA, grant nginx the low-port bind capability) under a single
  authorization prompt instead of one prompt per step.

## [0.3.0] - 2026-06-29

### Fixed
- Single instance: opening Laralux while it is already running now focuses the
  existing window instead of spawning a duplicate process (multiple instances
  previously fought over the same ports and crashed services).
- App icon now resolves in the dock/taskbar and app grid: the icon ships at
  standard sizes (32/128/256/512) so it lands in recognized hicolor
  directories, instead of a single non-standard 671×671 size that desktop
  environments ignored.

## [0.2.0] - 2026-06-29

### Added
- Sidebar brand logo now uses the Laralux "L" app icon for consistent branding.
- `scripts/install-dev-desktop.sh` registers a desktop entry so the app icon
  appears in the GNOME/Wayland dock/taskbar when running the dev build.

### Fixed
- App icon now shows in the GNOME/Wayland dock/taskbar: the desktop entry's
  `StartupWMClass` matches the running window's app_id (the executable basename),
  so the compositor associates the window with the entry's icon and name.
- Packaging: the Debian desktop entry and hicolor icon are named to match the
  bundle identifier (`com.laralux.linux`), so the icon also resolves on
  installed systems.

## [0.1.0] - 2026-06-29

Initial release.

### Added
- Native Linux system-tray + GUI manager (Tauri 2) for a local web-development
  stack, with realtime service status and one-click Start All / Stop All.
- Managed services downloaded as no-apt static binaries into `~/laralux`:
  nginx, PHP-FPM, MariaDB, PostgreSQL, MongoDB, Redis, Mailpit, and CoreDNS
  (PostgreSQL/MongoDB are opt-in via Settings).
- Pretty `*.dev` HTTPS with automatic mkcert SSL; multi-version tool switching.
- Sites management: create from templates, link existing folders, reverse
  proxy, and custom domains.
- Per-site Procfile process runner for background workers, with a per-site
  autostart flag.
- Bundled DbGate database client (MariaDB / PostgreSQL / MongoDB / Redis).
- App launch behavior: start on login, start minimized to tray, and auto-start
  services on launch.
- Debian packaging (`debian/` source package) and a GitHub Actions release
  workflow that builds the `.deb` and publishes a GitHub Release on `v*` tags.

[0.4.2]: https://github.com/thotam/laralux/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/thotam/laralux/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/thotam/laralux/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/thotam/laralux/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/thotam/laralux/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/thotam/laralux/releases/tag/v0.1.0
