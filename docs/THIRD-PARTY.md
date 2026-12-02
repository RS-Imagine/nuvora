# 第三方许可与用途

Nuvora 源码使用 MIT。Rust 与工具依赖的完整版本及校验值见根目录的 Cargo.lock 和 package-lock.json。

| 依赖或素材 | 用途 |
| --- | --- |
| Dioxus、Dioxus SSR、Router、Signals | 唯一的 UI 框架、客户端路由和静态渲染。MIT 或 Apache-2.0。 |
| workers-rs 和 worker-build | Cloudflare Worker、R2 和 Rust/WASM 构建。Apache-2.0。 |
| material-colors | HCT 种子调色。MIT 或 Apache-2.0。 |
| pulldown-cmark、katex-rs、rustc_lexer | Markdown、数学公式、Rust/JSON 代码高亮。pulldown-cmark 与 katex-rs 为 MIT，rustc_lexer 为 MIT 或 Apache-2.0。 |
| BLAKE3、subtle、imagesize、base64 | 内容验证、常量时间比较、图像尺寸读取与备份二进制编码。BLAKE3 可选 CC0 或 Apache-2.0 系列许可，subtle 为 BSD-3-Clause，imagesize 为 MIT，base64 为 MIT 或 Apache-2.0。 |
| Chrono、Serde、serde_json、URL、thiserror、anyhow | 时间校验、数据协议、URL、安全错误和工程工具。MIT 或 Apache-2.0。 |
| wasm-bindgen、web-sys、gloo-timers | WASM 和浏览器接口。MIT 或 Apache-2.0。 |
| Wrangler、esbuild、Binaryen、Playwright | 本地构建、部署打包与测试工具。Wrangler 为 MIT 或 Apache-2.0，esbuild 为 MIT，Binaryen 和 Playwright 为 Apache-2.0。 |
| CloudInk | Web Crypto 与发布协议参考。使用许可兼容的归属声明。 |
| FlClash、Prism UI | 视觉、主题角色与交互行为参考。 |
| Ansel Adams 摄影 | 公有领域浏览器测试图片。 |

[CloudInk MIT 声明](LICENSE-CloudInk) · [锁定的参考版本](REFERENCE-AUDIT.md) · [摄影来源](../tests/fixtures/README.md)

## 审计

RustSec 使用数据库提交 `8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8`。本次扫描发现 0 项漏洞，提示包括 chrono 的维护状态，以及可选 Desktop 构建链的 fxhash、paste、proc-macro-error、glib 和 rand 警告。原生 Gallery 构建范围应持续跟踪上游更新。

Wrangler 的本地模拟器依赖 ws。工具锁定 ws 8.23.0 以包含开放安全通告的修复，`npm audit` 二次验证为 0 项。

[RustSec 数据库](https://github.com/RustSec/advisory-db/tree/8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8) · [ws 安全通告](https://github.com/advisories/GHSA-37g9-w4hg-h9qr)
