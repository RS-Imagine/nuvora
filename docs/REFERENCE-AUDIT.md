# 设计与技术参考

## 视觉资料

| 参考 | 源码观察 | Nuvora 的决定 |
| --- | --- | --- |
| FlClash `deba70d80d2af509171f9c6465de9d14719f0399` | `lib/manager/theme_manager.dart` 将颜色、字体、明暗主题及过渡集中管理。布局与导航根据显示尺寸及平台变化。Prism UI 以本地插件路径接入。 | 主题语义集中，Reader 与 Studio 根据各自的内容密度选择布局。阅读正文采用独立排版，窄屏使用悬浮导航。 |
| Prism UI `ace24eedff50bcf66c0d052076e6f490629f80a5` | `lib/color.dart` 区分 Vivid、Tinted、Soft、Monochrome，并缓存明暗主题的配色；`shapes/` 描述平滑角部及形状过渡；`navigation_bar.dart` 管理选中态；`sheet.dart` 依据宽度、拖动和吸附状态调整弹层；`liquid_glass.dart` 包含淡色、高光、模糊和基于渲染器能力的降级。 | 使用独立 HCT 配色、CSS 形状和原生表单。使用浏览器支持的连续圆角、模糊和反射高光，在 WebView 上自动降级。移动弹层和桌面菜单共享令牌。 |
| Dioxus Components `8db95e8d6e024f3181547100ba74724db0793780`（`v0.7` 分支） | MIT 或 Apache-2.0。包含键盘选择、对话框、焦点捕获、菜单及 Tooltip。对话框依赖注入的焦点管理脚本。 | 优先采用可用的原生 `dialog`、`select` 和表单行为，复杂模式按需评估 Primitives。保留 Rust 接口与 WebView 兼容检查。 |

参考版本的 FlClash 和 Prism UI 均采用 GPLv3。Nuvora 的 Rust 组件、CSS、图标和视觉资源独立实现。

[FlClash](https://github.com/concord-net/FlClash/tree/deba70d80d2af509171f9c6465de9d14719f0399) · [Prism UI](https://github.com/chen08209/prism_ui/tree/ace24eedff50bcf66c0d052076e6f490629f80a5) · [Dioxus Components](https://github.com/DioxusLabs/components/tree/8db95e8d6e024f3181547100ba74724db0793780)

## 技术版本与验证路径

2026-12-02 查询官方发布与软件包注册表。Rust 稳定版是 1.100.1。Dioxus CLI 的最新稳定版是 0.7.11，实际使用的 CLI、应用运行时和 `dioxus-ssr` 使用 crates.io 发布的 0.7.10。GitHub v0.7.11 发布存在，直接将应用 crate 锁定到 0.7.11 会导致 Cargo 解析失败。workers-rs 与 worker-build 使用 0.9.0，Wrangler 使用 4.170.0。

[Rust 稳定分发](https://static.rust-lang.org/dist/channel-rust-stable.toml) · [Dioxus CLI 发布](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.11) · [Dioxus crate](https://crates.io/crates/dioxus/0.7.10) · [dioxus-ssr crate](https://crates.io/crates/dioxus-ssr/0.7.10) · [workers-rs 发布](https://github.com/cloudflare/workers-rs/releases/tag/v0.9.0) · [Wrangler](https://www.npmjs.com/package/wrangler/v/4.170.0)

Dioxus SSR 源码保留了普通渲染和带水合标记的预渲染。Reader 使用普通静态输出，Studio 使用独立的 Dioxus Web 二进制。由测试确认同一个共享组件在原生、窗口 WASM 与 Worker 中的输出。Cloudflare 官方 R2 API 提供带 `etagMatches` 和 `etagDoesNotMatch` 的条件写入；本地原型验证实际序列。

[Dioxus SSR API](https://docs.rs/dioxus-ssr/0.7.10/dioxus_ssr/) · [R2 Workers API](https://developers.cloudflare.com/r2/api/workers/workers-api-reference/) · [Workers HTMLRewriter](https://developers.cloudflare.com/workers/runtime-apis/html-rewriter/) · [Workers 限额](https://developers.cloudflare.com/workers/platform/limits/)

## 初始基线

CloudInk 上游 Rust workspace 使用 Rust 1.100.1 执行 `cargo +stable test --locked --workspace`，退出码为 0，46 项通过。该命令覆盖 Rust 内容、导入、发布、阅读、设置和短记测试。CloudInk 的浏览器套件和生产延迟应通过独立实验获得。详见 [测试记录](TESTING.md)。
