# 实施验收

- [x] 审计 CloudInk 两个版本、FlClash、Prism UI 和 Dioxus，记录源码、许可、迁移边界与 46 项 Rust 基线测试。
- [x] 以相同输入比较原生、Chromium、独立 Web Worker 和本地 Cloudflare Worker 的 RSX HTML。验证 HTMLRewriter、资产绑定和 R2 ETag。
- [x] 构建 Core、独立 UI、静态 Reader、Studio、类型化客户端、Worker 和 xtask。
- [x] 通过浏览器和本地 R2 验证初始化、登录、编辑、预览、自动保存、增量发布、旧地址重定向、撤销与备份恢复。
- [x] 验证同源和 CSRF、条件更新、未发布媒体、文件摘要、三端一致性、旧资源、历史快照、发布中断后继续与取消。
- [x] 完成 Rust、Clippy、浏览器、Gallery 和 Wrangler 打包检查，记录依赖扫描。
- [x] 在 Linux 的 GTK/WebKitGTK 原生窗口渲染 Gallery，保存实际截图及全流程性能结果。
- [ ] 独立 Cloudflare 生产形态环境的配额、延迟和长期运行验证。
- [ ] CloudInk 离线导入，以及其余 WebView、IME 和移动真机验证。
