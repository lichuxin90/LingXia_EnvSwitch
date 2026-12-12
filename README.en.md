<h1 align="center">LingXia · EnvSwitch</h1>

<p align="center"><strong>The right runtime follows your project.</strong></p>

<p align="center">
  <img src="./docs/media/envswitch-banner.png" alt="EnvSwitch banner showing the same node --version command running Node.js 22 in the dashboard project and Node.js 20 in the legacy project.">
</p>

<p align="center">
  <a href="https://envswitch.320300.com/en/">Official website</a> ·
  <a href="https://github.com/lichuxin90/LingXia_EnvSwitch/releases"><strong>Downloads</strong></a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="README.md">简体中文</a> ·
  <a href="https://github.com/lichuxin90/LingXia_EnvSwitch/issues">Report an issue</a>
</p>

Keep a legacy project running while you try a newer tool. EnvSwitch brings Node.js, Python, Go, PyPy, PHP, MySQL, Bun, and Deno into one desktop app. Change project directories to pick up the version each project pins. Give Windows apps their own runtime profiles, and share a single installation across projects that use the same version.

## Install and Get Started

On Windows x64, choose the `.msi` installer from Releases or extract the portable archive and launch `EnvSwitch.exe`. The Windows app requires the WebView2 Runtime. On macOS, choose the `.dmg` for your processor. On Linux x64, use the `.deb` or AppImage. The project is primarily tested on Windows 10/11. Check the in-app catalog for the versions and platforms offered by each runtime.

1. On first launch, confirm the data directory, such as `envswitch-data` beside the program or `D:\envswitch-data`. This directory holds runtimes, downloads, and settings.
2. Choose a runtime from the sidebar, install the versions you need, and set a global default. Home can also detect existing installations so you can adopt them or keep them alongside EnvSwitch.
3. Select **Run check** on Home to inspect PATH, forwarders, and shell integration. Follow the results to rebuild missing forwarders or configure the current user's PATH.
4. Reopen the terminal and confirm the active version. This example assumes Node.js is installed.

   ```powershell
   envswitch-shim status
   node --version
   npm --version
   ```

## Supported Runtimes

| Runtime | Common commands | Notes |
| --- | --- | --- |
| Node.js | `node`, `npm`, `npx` | Configurable npm registry |
| Python | `python`, `python3`, `pip`, `pip3` | Configurable PyPI index |
| Go | `go`, `gofmt` | Subcommands such as `go vet` run with the selected Go version |
| PyPy | `pypy`, `pypy3` | Listed under Python in the sidebar |
| PHP | `php`, `php-cgi`, `composer` | Online installation targets Windows x64. Composer needs an existing `composer.phar` |
| MySQL | `mysql`, `mysqld`, `mysqldump` | Online installation uses official Windows x64 packages. Database initialization, service setup, and migration are manual |
| Bun | `bun`, `bunx` | Can use the configured npm registry |
| Deno | `deno` | Separate binary download, npm registry, and JSR settings |

## Switch Versions by Project

Add a `.tool-versions` file to the project root with one runtime and one installed version per line:

```text
node 22.14.0
python 3.12.11
```

The **Project pin** page can write the same file. When PATH resolves a command to an EnvSwitch forwarder, it reads version declarations from the current directory and its parents. With no applicable declaration, it uses the global default or the sole installed version if no default is set. Global lock suspends project declarations. Install any explicitly pinned version before using it.

```mermaid
flowchart LR
    A["Terminal or app launched with EnvSwitch"] --> B["Find command through PATH"]
    B --> C["EnvSwitch forwarder"]
    C --> D["Read app profile, project pin, or global default"]
    D --> E["Run the selected installed version"]
```

## Use Managed Runtimes in Windows Apps

Home can detect CC Switch, VS Code, Cursor, and Windsurf. Add another program's `.exe` under **Environment & Terminal → App compatibility**.

1. Select an installed version for each runtime the app needs. Leave a selection blank to follow project and global settings.
2. Save the profile and quit the original app completely, including any tray process.
3. Open EnvSwitch with standard permissions and select **Launch with EnvSwitch** on the app's row.

The launch puts EnvSwitch forwarders first in PATH for that app and its child processes. Commands such as `npm.cmd` can use managed versions when resolved through PATH. npm scripts use the same Node.js version as npm. A version configured in the app profile takes priority over the project pin and global default.

Apps that use bundled runtimes, fixed executable paths, or WSL manage those runtimes through their own settings. For packages that require a particular Node.js version, select a suitable installed version in the app's compatibility profile.

## Sources, Offline Imports, and Data

- **Download sources & proxy** lets you configure runtime binary sources and package registries. Supported sources can be tested automatically or selected manually. npm, PyPI, Composer, and JSR have their own registry settings.
- For offline installs, import an official archive for your platform and architecture. Keep the runtime name and version in the filename. Bun and Deno filenames may need a version prefix. EnvSwitch checks downloaded files against SHA256 when the source provides a checksum.
- `installs/` holds runtimes, `shims/` holds command forwarders, `cache/` holds downloads, `config/` holds settings and install records, `backups/` holds PATH backups, and `logs/` holds logs.
- Keep the data directory when upgrading the portable app. If it lives elsewhere, keep `envswitch-data.location` beside the executable or set `ENVSWITCH_HOME` for the process.
- The AI clients page can write shared runtime instructions to supported project rules files. The interface supports Simplified Chinese, Traditional Chinese, English, and Japanese. Terminal output and some errors are in Chinese.

## Troubleshooting

| Symptom | What to Check |
| --- | --- |
| The terminal still runs the old version | Reopen the terminal and run `envswitch-shim status`. In PowerShell, use `Get-Command node, npm -All` to see which commands take priority. When a standalone install appears earlier in the system PATH, a compatible launch can give EnvSwitch priority for that app. |
| The project pin has no effect | Confirm the terminal is inside the project and the pinned version is installed. Check the automatic switching and global lock settings. |
| CC Switch fails to install an npm app | Fully quit CC Switch, then launch it from EnvSwitch. Make sure its configured Node.js version meets the package requirements. Use npm's original error to check the registry, proxy, or package. |
| You want to undo PATH changes | Use **Environment & Terminal** to remove the current user's entry or restore a current-user backup. To remove a legacy Windows system-wide entry, open EnvSwitch as administrator and remove that entry separately. |

Run `envswitch-shim help` for the full command list:

| Command | Purpose |
| --- | --- |
| `envswitch-shim status` | Show selected versions, how they were selected, and the forwarder directory's position in PATH |
| `envswitch-shim run node --version` | Run the project's selected Node.js. If an exact project pin is missing, install it in the background first |
| `envswitch-shim install node 22.14.0` | Install the specified version into the EnvSwitch data directory |
| `envswitch-shim use node 22.14.0` | Pin the current directory to the installed Node.js 22.14.0 |
| `envswitch-shim unuse node` | Remove the current project's Node.js pin |
| `envswitch-shim global node 22.14.0` | Set the global Node.js default |
| `envswitch-shim shims sync` | Rebuild forwarders for installed runtimes |
| `envswitch-shim hooks` | Show shell integration status. Use `on` or `off` to change it |

## Build from Source

The project uses Tauri 2, Rust 2024, Svelte 5, and TypeScript. Use Node.js 24, pnpm 8, and stable Rust to match CI. Windows requires the MSVC C++ build tools and WebView2. See the [release workflow](.github/workflows/release.yml) for other platforms' build dependencies.

```bash
pnpm install --frozen-lockfile
pnpm stage:shim
pnpm tauri dev
```

Run `pnpm check` to check the frontend or `pnpm tauri build` to build installers for the current platform. On Windows, `node scripts/publish.mjs` builds the portable executable at `publish/envswitch.exe`.

## License

Distributed under the **MIT License with Commons Clause**. Distribution requires preserving the copyright and license notices, giving prominent credit to LingXia · EnvSwitch and its author Li Chuxin, and marking modifications. See [LICENSE](LICENSE) for the full terms and restrictions on selling the software.
