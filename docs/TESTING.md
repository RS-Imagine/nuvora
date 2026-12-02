# 测试、性能与已知限制

验证日期为 2026-12-02。使用 Rust 1.100.1、Dioxus 与 DX 0.7.10、workers-rs 0.9.0、Wrangler 4.170.0、Node.js 24.19.0 和 Chromium 151.0.7922.173。浏览器测试生成临时账户并使用独立的本地 R2 目录。

## 测试范围

| 检查 | 证据 |
| --- | --- |
| CloudInk 基线 | 上游 `7823bfa` 的 Rust workspace 测试通过 46 项。 |
| Phase 1 原型 | Rust 原生、Dioxus Web 浏览器、独立 Web Worker 和本地 Cloudflare Worker 的 RSX 输出逐字节相同。原型验证了 R2 条件创建/更新、HTMLRewriter、静态资源绑定和 Signals。 |
| 单元及集成 | Nuvora 原生 Rust 8 项测试覆盖内容模型、地址、Markdown、图片引用、发布选择、静态文档、公开索引和 HCT 对比。 |
| 构建及静态检查 | `cargo xtask check` 包含原生、Studio Web、Gallery Web 和 Worker WASM 的格式及 Clippy 检查。 |
| 本地端到端 | Chromium 与 Wrangler 覆盖初始化、登录、保存/自动保存、实时预览、图片、首次发布、更新、地址重定向、主题更新、旧 CSS、版本历史、撤销、备份恢复、条件写入、Origin 和 CSRF。测试在认证流程中施加 Cloudflare 线上 PBKDF2 的 100,000 次迭代上限。 |
| 发布校验 | 浏览器与原生 Rust 对同一快照计算了相同的文件摘要，且 Worker 接受规范输出。独立用例检查错误摘要、未完整提交、重载后继续、取消和迟到提交。 |
| Reader | 关闭 JavaScript 浏览文章，检查 HTML、MathML、代码高亮、目录、RSS、Sitemap、图片权限、HEAD、ETag 和主题持久化。 |
| UI Gallery | Chromium 验证禁用与加载状态、键盘焦点、Escape、弹层、主题、减少动效、关闭透明度与 390px 视口。 |
| Linux | Rust 原生构建启动 GTK 3.24.49、WebKitGTK 2.52.6 的 Gallery，获取实际窗口截图。验证使用 Xvfb 和用户级 SDK。在环境中的嵌套隔离受限时，截图进程使用外层只读、无网络沙箱。 |
| 依赖 | RustSec 2026-12-01 快照报告 0 项漏洞，保留 chrono 的维护提示，以及部分可选桌面依赖的维护和健全性提示。npm 审计报告 0 项。 |
| 部署打包 | Wrangler dry-run 构建并检查 Worker 及静态资源包。 |

## 性能

| 构建资源 | 原始大小 | 压缩大小 |
| --- | ---: | ---: |
| 文章 HTML | 7.38 KiB | 2.48 KiB |
| Reader CSS | 25.32 KiB | 5.59 KiB |
| Reader JS | 4.19 KiB | 1.50 KiB |
| Studio CSS | 34.36 KiB | 6.89 KiB |
| Studio JS | 57.63 KiB | 13.77 KiB |
| Studio WASM | 2,909.44 KiB | 1,103.62 KiB |
| Worker WASM | 3,364.30 KiB | 957.56 KiB |

Reader 首页首次内容绘制为 140 ms，390px 视口为 300 ms，Studio 初始登录页为 448 ms。Markdown 输入到可见预览为 224 ms。首次发布和一次改稿发布分别为 821 ms 与 2040 ms。该次改稿上传 2 份文件并复用 19 份。Wrangler dry-run 的 Worker 总打包量为 3413.01 KiB，gzip 后为 967.00 KiB。

Phase 1 的 500 个简化 RSX 页面共 2,007,390 字节，独立 Web Worker 用时 58.1 ms，WASM 线性内存由 1,114,112 增至 1,179,648 字节。原生 500 篇 Markdown 文章的实际 Reader 测试生成 518 个文件，共 6,237,906 字节。这组原生测试使用 Cargo dev profile，生成时间约 3.76 秒。

这些指标来自本地回环连接、桌面 Chromium 和 390px 移动视口。图片使用公有领域测试样本。端到端结果包含浏览器调度、本地 Worker 和 R2 模拟器。CloudInk 的 46 项是功能基线。真实性能比较需在两套正式模板上使用同一个公开语料和相同硬件。

[原始端到端指标](test-metrics.json) · [原型证据](adr/0001-static-reader.md) · [图片许可](../tests/fixtures/README.md)

## 截图

[Reader 首页](screenshots/reader.png) · [文章详情](screenshots/article.png) · [移动端 Reader](screenshots/reader-mobile.png) · [Studio 编辑与预览](screenshots/studio.png) · [Web Gallery](screenshots/gallery.png) · [Linux Gallery](screenshots/gallery-linux.png)

## 已知限制与后续验证

- 生产验证需使用独立 Cloudflare 环境。仍需测量实际 Worker CPU、R2 延迟、并发负载、移动真机与弱网性能。
- Linux 的验证覆盖 Gallery 原生构建和渲染。完整原生客户端、移动端安全存储及网络适配、Windows/macOS/Android/iOS 的 WebView 验证仍在后续范围。
- 备份使用 Nuvora 自身的带摘要 JSON 格式。CloudInk 原稿离线转换、ZIP 兼容恢复、历史版本直接回滚和响应式图片变体仍在后续范围。当前支持读取历史快照和保留旧的内容寻址样式。
- 编辑器使用原生 textarea、R2 自动保存与去抖预览。中文文本已通过浏览器往返。真实中文输入法组合、超长文章下的光标/撤销压力测试与更多高亮语法仍需专项验证。
- 当前管理库上限为 500 个内容条目、500 张图片和 6 MiB 源数据。单文件渲染上限 3 MiB。最新 24 个版本可从 Studio 查看，旧源和发布资源保留在 R2。
