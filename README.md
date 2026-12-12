<h1 align="center">灵匣 · EnvSwitch</h1>

<p align="center"><strong>让运行时跟着项目走，把注意力留给代码。</strong></p>

<p align="center">
  <img src="./docs/media/envswitch-banner.png" alt="灵匣 · EnvSwitch 宣传图。同一个 node --version 命令，在 dashboard 项目中运行 Node.js 22，在 legacy 项目中运行 Node.js 20。">
</p>

<p align="center">
  <a href="https://envswitch.320300.com/">官网</a> ·
  <a href="https://github.com/lichuxin90/LingXia_EnvSwitch/releases"><strong>下载安装包</strong></a> ·
  <a href="CHANGELOG.md">更新日志</a> ·
  <a href="README.en.md">English</a> ·
  <a href="https://github.com/lichuxin90/LingXia_EnvSwitch/issues">问题反馈</a>
</p>

白天维护旧项目，转身又要试一个新工具？灵匣把 Node.js、Python、Go、PyPy、PHP、MySQL、Bun 和 Deno 收进同一个桌面工具。新老版本可以并存，切到项目目录就能用它指定的版本。Windows 应用也能保存自己的运行时配置。两个项目需要同一版本时，共用一份安装。

## 安装与上手

Windows x64 可在 Releases 选择 `.msi` 安装包，或解压便携版后运行 `EnvSwitch.exe`。Windows 版需要 WebView2 Runtime。macOS 按芯片架构选择 `.dmg`，Linux x64 可选择 `.deb` 或 AppImage。项目主要在 Windows 10/11 上验证，各运行时的可用版本和平台以应用内清单为准。

1. 首次打开时确认数据目录，例如程序旁的 `envswitch-data` 或 `D:\envswitch-data`。运行时、下载缓存和配置集中保存在这里。
2. 在侧栏选择运行时并安装所需版本，再将常用版本设为全局默认。首页也可以检测已有安装，选择纳入管理或继续共存。
3. 在首页点「一键检测」，检查 PATH、转发文件和终端集成。根据结果补齐转发文件或配置当前用户的 PATH。
4. 重新打开终端，核对实际运行的版本。以下示例以已安装 Node.js 为例。

   ```powershell
   envswitch-shim status
   node --version
   npm --version
   ```

## 支持的运行时

| 运行时 | 常用命令 | 说明 |
| --- | --- | --- |
| Node.js | `node`、`npm`、`npx` | 可单独选择 npm 仓库 |
| Python | `python`、`python3`、`pip`、`pip3` | 可单独选择 PyPI 源 |
| Go | `go`、`gofmt` | `go vet` 等子命令随所选 Go 版本运行 |
| PyPy | `pypy`、`pypy3` | 在侧栏的 Python 分组下 |
| PHP | `php`、`php-cgi`、`composer` | 在线安装面向 Windows x64。Composer 需要已有的 `composer.phar` |
| MySQL | `mysql`、`mysqld`、`mysqldump` | 在线安装使用官方 Windows x64 包。数据库初始化、服务配置和迁移由用户管理 |
| Bun | `bun`、`bunx` | 可使用配置的 npm 仓库 |
| Deno | `deno` | 可分别配置二进制下载源、npm 仓库和 JSR 源 |

## 按项目切换版本

在项目根目录添加 `.tool-versions`，每行写一个运行时和一个本机已安装的版本。例如：

```text
node 22.14.0
python 3.12.11
```

也可以在「项目锁」页面选目录和版本，应用会写入同一个文件。命令进入 EnvSwitch 转发目录后，转发器读取当前目录及其父目录的声明。没有适用声明时，使用全局默认版本。只有一个版本且未设置默认时，会使用该版本。开启全局锁定后，项目声明暂停生效。项目明确指定的版本缺失时，请先安装对应版本。

```mermaid
flowchart LR
    A["终端或兼容启动的应用"] --> B["通过 PATH 查找命令"]
    B --> C["EnvSwitch 转发器"]
    C --> D["读取应用配置、项目声明或全局默认"]
    D --> E["运行对应的已安装版本"]
```

## 让 Windows 应用使用受管版本

首页会提示检测到的 CC Switch、VS Code、Cursor 和 Windsurf。其他软件可以在「环境变量与终端 → 应用兼容」手动添加 `.exe`。

1. 在应用的兼容配置中为需要的运行时选择一个已安装版本。留空的项目沿用项目和全局设置。
2. 保存配置，然后完全退出原来的应用，包括托盘中的进程。
3. 以普通权限打开灵匣，从该应用的配置行点「兼容启动」。

兼容启动会把 EnvSwitch 转发目录放到该应用及其子进程的 PATH 前面。通过 PATH 查找的 `npm.cmd` 等命令可以使用受管版本，npm 子脚本也会沿用这次调用所选的 Node.js。已保存的应用版本会优先于项目声明和全局默认。

使用内置运行时、写死可执行文件绝对路径或在 WSL 中启动的程序，由对应软件管理其运行时。安装依赖要求的 Node.js 版本，可以在应用兼容配置里手动指定。

## 下载源、离线导入与数据

- 在「下载源与代理」可按运行时配置二进制下载源和对应的依赖仓库。支持的源可自动测速或手动指定。npm、PyPI、Composer 和 JSR 等依赖仓库有各自的配置入口。
- 网络受限时，可以导入与本机平台和架构匹配的官方离线压缩包。保留文件名里的工具名和版本号。Bun 和 Deno 的原包名可能不带版本号，导入前可以加上版本号前缀。若源提供 SHA256，EnvSwitch 会核对下载文件。
- `installs/` 存放运行时，`shims/` 存放命令入口，`cache/` 存放下载缓存，`config/` 存放配置和安装记录，`backups/` 存放 PATH 备份，`logs/` 存放日志。
- 升级便携版时保留原数据目录。若数据在别处，保留程序旁的 `envswitch-data.location` 指路文件，或为进程设置 `ENVSWITCH_HOME`。
- AI 客户端页可以把统一的运行时说明写入支持的项目规则文件。界面支持简体中文、繁體中文、English 和日本語。终端输出和部分错误信息保持中文。

## 常见问题

| 现象 | 排查方法 |
| --- | --- |
| 终端仍在使用旧版本 | 重开终端，运行 `envswitch-shim status`。在 PowerShell 中用 `Get-Command node, npm -All` 查看同名命令的查找顺序。系统 PATH 中的独立安装排在前面时，可使用应用兼容启动来调整该应用的查找顺序。 |
| 项目版本未生效 | 确认终端在项目目录内，声明的版本已安装，并检查自动切换和全局锁定开关。 |
| CC Switch 安装 npm 应用失败 | 完全退出 CC Switch 后，从灵匣兼容启动。确认配置的 Node.js 满足目标包的版本要求，再根据 npm 的原始报错检查仓库、代理或目标包。 |
| 想撤销 PATH 接入 | 在「环境变量与终端」摘掉当前用户的条目，或恢复当前用户的 PATH 备份。Windows 旧的系统级条目需要以管理员身份打开灵匣，再单独摘除。 |

更多命令可运行 `envswitch-shim help` 查看：

| 命令 | 用途 |
| --- | --- |
| `envswitch-shim status` | 查看版本、生效原因和转发目录在 PATH 中的位置 |
| `envswitch-shim run node --version` | 使用项目选中的 Node.js。项目锁定的完整版本缺失时，后台安装后继续执行 |
| `envswitch-shim install node 22.14.0` | 将指定版本安装到 EnvSwitch 数据目录 |
| `envswitch-shim use node 22.14.0` | 在当前目录将 Node.js 固定为已安装的 22.14.0 |
| `envswitch-shim unuse node` | 移除当前项目对 Node.js 的固定版本 |
| `envswitch-shim global node 22.14.0` | 设置 Node.js 的全局默认版本 |
| `envswitch-shim shims sync` | 重新生成已安装运行时的转发文件 |
| `envswitch-shim hooks` | 查看终端集成状态，可用 `on` 或 `off` 启停 |

## 从源码运行

项目使用 Tauri 2、Rust 2024、Svelte 5 和 TypeScript。开发环境与 CI 对齐，使用 Node.js 24、pnpm 8 和稳定版 Rust。Windows 需有 MSVC C++ 构建工具和 WebView2。其他平台的构建依赖见 [发布工作流](.github/workflows/release.yml)。

```bash
pnpm install --frozen-lockfile
pnpm stage:shim
pnpm tauri dev
```

`pnpm check` 检查前端，`pnpm tauri build` 构建当前平台的安装包。Windows 本地可用 `node scripts/publish.mjs` 将便携程序编译到 `publish/envswitch.exe`。

## 许可证

本项目采用 **MIT License with Commons Clause**。分发须保留版权和许可声明，在明显位置署名灵匣 · EnvSwitch 及作者李初心，并标明修改内容。收费销售相关限制以 [LICENSE](LICENSE) 原文为准。
