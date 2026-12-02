# CloudInk 迁移审计

核对日期为 2026-12-02。工作区 CloudInk 检出为 `75fd7860d44c9875f60c67b85c079bc75d19f9d0`，其中 Worker 仍主要由 TypeScript 实现。下表以上游 `7823bfa807a7404e35e9d8bef9661a1669ba730f` 为准。该提交已采用 Rust Worker。构建和测试在独立的参考检出中运行。

[CloudInk 旧提交](https://github.com/RS-Imagine/cloudink/tree/75fd7860d44c9875f60c67b85c079bc75d19f9d0) · [CloudInk 迁移基线](https://github.com/RS-Imagine/cloudink/tree/7823bfa807a7404e35e9d8bef9661a1669ba730f) · [MIT 许可证](https://github.com/RS-Imagine/cloudink/blob/7823bfa807a7404e35e9d8bef9661a1669ba730f/LICENSE)

| CloudInk 能力和源码 | 迁移处理 | 应保留的约束 |
| --- | --- | --- |
| `Cargo.toml`、`blog-core`、`sitegen`、`blog-wasm`、`worker` 和 `xtask` | 适配 | CloudInk 有三个 Cargo 工作空间。Nuvora 用包与渲染器特性区分本机、浏览器及 Worker 构建。 |
| `blog-core/src/models.rs`、`store.rs`、`authors.rs` | 整理后复用 | 标题、日期、短记、公开署名、别名和地址均需验证。保存与发布分离。选用 BLAKE3 派生作者地址。 |
| `markdown.rs`、`math.rs`、`import.rs` | 整理后复用 | Pulldown-cmark + Rust KaTeX。数学处理尊重代码与转义。Markdown 和公式源属于不可信内容。TOML 原稿的兼容导入独立处理。 |
| `render.rs`、`bundle.rs`、`blog-wasm/src/lib.rs` | 重设计 | 一套 RSX 同时生成静态正文与预览。渲染环境之间的文件内容和模板指纹一致。站点仍可脱离 WASM 阅读。 |
| `blog-core/build.rs` | 可直接复用算法 | 按路径排序，用带长度前缀的路径与内容生成 BLAKE3 指纹。扩大覆盖范围到 RSX、UI 和 Reader 资源。 |
| `publishing.rs`、`browser_publish.rs` | 适配 | 快照反映单次指定发布操作。上传可增量进行。取消、提交及并发通过条件更新裁决。保留当前版本直到完整提交。 |
| `auth.rs`、`runtime.rs` | 整理后复用 | 单账户条件初始化、随机盐、Web Crypto PBKDF2、随机会话、Cookie 标志、账号版本失效、同源/CSRF 及登录限流。 |
| `storage.rs`、`drafts.rs`、`draft_listing.rs`、`reference_index.rs` | 适配 | 保持 R2 私有。写操作使用 ETag。地址、内容引用及备份写入要有一致事务边界。 |
| `media.rs`、`image_header.rs`、`image_library.rs`、`image_references.rs`、`icon.rs` | 整理后复用头部校验，适配图片库 | 校验真实媒体类型和尺寸。可追加 WebP 变体。删除须核对草稿、当前发布和正在发布的内容，旧版本资源可继续使用。 |
| `page_rendering.rs`、`html_rewriter.rs`、`router.rs` | 重设计 | CloudInk 对浏览器生成的 HTML 做标签、属性与脚本处理。Nuvora 优先在 Markdown 入口限制 HTML，并在提交时核对发布文件与可信渲染器的输出。 |
| `reader.rs`、`public_cache.rs`、`site_assets.rs` | 适配 | 明确的公开路由，版本化资源和 ETag。公开 HTML 可重新验证，历史页面使用的资源应持续存在。 |
| `backup.rs`、`backup_jobs.rs` | 适配 | 校验文件、限制资源与覆盖行为。导入仅影响草稿。备份排除凭据、会话、渲染产物及当前指针。 |
| `post_addresses.rs`、`authors.rs` | 适配 | 保持 `/post/<slug>/` 原生链接。旧地址直达当前地址，保留查询字符串。冲突时保留原稿和线上地址。 |
| `feed.rs`、`discovery.rs` | 适配 | XML 转义、绝对链接、公开内容. 发布时生成 RSS、Sitemap 和 robots.txt。 |
| `assets/`、`cloud-admin/ui/`、`docs/design/` | 重设计 | 继承排版、可访问性与发布反馈约束。由 Nuvora UI 统一主题和组件。 |
| `crates/worker/src/maintenance.rs`、`wrangler.jsonc`、`crates/xtask` | 适配 | 自动维护必须局限于已验证的对象范围。构建产物与账号、现有数据相互独立。 |
| `blog-core/tests`、`cloud-web/test`、`.github/workflows` | 适配 | 移植行为验收条件，覆盖并发、地址、备份、图片、发布、读者以及编辑体验。 |
| 统计、PWA 服务工作线程、构建缓存的远程 R2 存储 | 无需迁移 | 从 Nuvora 首版移除对这些可选能力的依赖。 |

## 数据边界

Nuvora 使用独立的存储格式及存储桶。CloudInk 的站点、原稿、媒体元数据与备份格式可通过离线转换兼容。完整 ZIP 互通需单独验证。账户、盐、会话数据及线上发布指针没有导入路径。参见 [安全设计](SECURITY.md)。

## 当前实现

已承接选择性发布、不可变快照、增量上传、R2 条件写入、BLAKE3 模板指纹、静态 HTML、账号及会话控制、旧文章地址、媒体引用保护、发现文件和草稿恢复。CloudInk 的 Web Crypto 集成在 MIT 许可下适配，完整版权声明记录在第三方许可中。数据层采用 Nuvora 的聚合草稿与独立发布存储格式。

[架构](ARCHITECTURE.md) · [CloudInk 许可声明](LICENSE-CloudInk)

CloudInk ZIP、托管图片优化、网站自定义图标、PWA 和原始原稿导入当前需要独立兼容工作。Nuvora 的备份恢复已经在本地通过。

[验证与限制](TESTING.md)
