# 0001 · 静态 RSX 与浏览器发布

2026-12-02，接受。

浏览器、独立 Web Worker 和本地 Cloudflare Worker 均能执行与原生一致的 `dioxus-ssr` 渲染。相同 RSX 正文由同一 Rust crate 生成。公开 Reader 使用完整 HTML 与原生链接，主题初始化与本地搜索使用小型浏览器脚本。Dioxus Web 运行时只用于 Studio 和独立 Gallery。

浏览器根据不可变快照生成发布文件，并通过摘要跳过已存在的文件内容。Cloudflare Worker 逐文件运行相同的无客户端依赖渲染器，将规范输出摘要与上传内容比对。提交验证后用 R2 ETag 更新唯一指针。HTMLRewriter 原型验证成功，正式发布验证选择逐文件校验与受限 Markdown 管道，避免二次 HTML 重写改变主题和有效模板字节。

Dioxus v0.7.10 的 RSX 元素提供 head 和 body，最外层 html、语言属性及 doctype 由固定文档封装生成。纯 SSR 使用无平台渲染器特性，浏览器二进制单独启用 Web。

原型在 Chromium 151 下测试 500 个约 4 KiB 的 RSX 页面，输出共 2,007,390 字节，独立 Web Worker 的生成用时 58.1 ms。WASM 线性内存从 1,114,112 字节增到 1,179,648 字节。该测试不包括文章解析、公式、图片、网络或 R2 写入。
