# 本地开发

需要 Rust 1.100.1 与 wasm32-unknown-unknown、Node.js 22.12 以上、DX 0.7.10、worker-build 0.9.0 和 wasm-bindgen CLI 0.2.130。进入目录时 rustup 按 `rust-toolchain.toml` 安装工具链。

```sh
cargo install --locked dioxus-cli --version 0.7.10
cargo install --locked worker-build --version 0.9.0
cargo install --locked wasm-bindgen-cli --version 0.2.130
npm ci
```

可使用官方 DX 发布包以缩短安装时间。Dioxus CLI 0.7.10 与 Dioxus crate 0.7.10 配套。Wrangler、esbuild、Binaryen 和 Playwright 通过 npm 锁定版本。Node.js 用于构建和测试。

[DX 官方发布](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10)

在首次运行前复制给出的变量示例，并设置一个仅供本机测试的随机初始化口令。`.dev.vars` 由 Git 忽略。

```sh
cp .dev.vars.example .dev.vars
cargo xtask dev
```

在 `http://127.0.0.1:8787/studio/` 输入初始化口令与新账号资料。公开 Reader 是 `http://127.0.0.1:8787/`。首次发布前站点有真实空状态。Wrangler 的 R2 数据使用本地持久化；浏览器测试创建独立的短期存储。

| 命令 | 用法 |
| --- | --- |
| `cargo xtask dev` | 生成资产，启动本地 Wrangler。已有产物时可传 `--no-build`。 |
| `cargo xtask ui` | 单独启动 Gallery。默认浏览器端口 3001。 |
| `cargo xtask build` | 构建 `dist/web` 静态资源及 `dist/edge` 模块。 |
| `cargo xtask check` | 格式检查、原生 Clippy、三类浏览器/Worker 目标的 Clippy。 |
| `cargo xtask test` | 运行原生测试。加入 `--browser` 可运行本地 R2 与 Chromium 的集成套件。 |
| `cargo xtask deploy --dry-run` | 构建并校验 Wrangler 打包。 |

手动运行浏览器验收套件可使用 `node tests/e2e.mjs --capture`。命令会保存当地的测量值和截图。可通过 `NUVORA_CHROMIUM` 指定 Chromium 路径，或使用 `npx playwright install chromium` 安装配套浏览器。

桌面 Gallery 使用 `cargo xtask ui --desktop`。Linux 需要 GTK 3、WebKitGTK 4.1 的开发包及可用的显示会话。

[测试证据和平台状态](TESTING.md)
