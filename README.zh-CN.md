# Nuvora · 云境

*A quiet space for your thoughts.*

Nuvora 是一套基于 Rust 和 Dioxus 的个人内容创作与发布系统。用 Studio 保存草稿、预览文章并按篇发布。Reader 提供可直接加载的静态 HTML。草稿、账户、图片和发布版本存储在一个私有 R2 桶，由单个 Cloudflare Worker 提供服务。

- Reader 支持 Markdown、MathML、Rust 和 JSON 代码高亮、文章目录、短记、作者、标签、归档、搜索、阅读设置、RSS 和站点地图。
- Studio 支持初始化账户、草稿保存和自动保存、实时预览、增量发布与撤销、地址重定向、图片库、主题设置和备份恢复。
- Nuvora UI 提供可独立复用的 Dioxus 组件、种子色主题、导航和弹层。Gallery 可单独运行。

## 部署到 Cloudflare

使用此按钮创建新的 Nuvora 站点。

[![部署到 Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/RS-Imagine/nuvora)

Cloudflare 会在你的 GitHub 账号中创建仓库，预填构建和部署命令，并创建 Worker 和私有 R2 桶。为站点生成随机 `SETUP_TOKEN` 并填入部署表单。部署成功后，用同一个值在 `/studio/` 创建管理员账户。

如果要用已有的 Fork 创建新站点，在 Workers & Pages 中选择 **Create application → GitHub**，再选中自己的 Fork。 [导入已有 Fork](https://dash.cloudflare.com/?to=/:account/workers-and-pages/create)

如果站点已经部署，在现有 Worker 的 **Settings → Builds** 中操作。 [更新已有 Worker](docs/DEPLOYMENT.md#为现有-worker-连接仓库)

## 本地开发

按开发指南安装固定版本的工具并设置本地初始化口令。运行 `cargo xtask dev` 后访问 `http://127.0.0.1:8787/` 和 `http://127.0.0.1:8787/studio/`。用 `cargo xtask ui` 打开组件 Gallery。

[本地开发](docs/DEVELOPMENT.md) · [部署](docs/DEPLOYMENT.md)

[架构](docs/ARCHITECTURE.md) · [设计系统](docs/DESIGN-SYSTEM.md) · [安全](docs/SECURITY.md) · [CloudInk 功能继承](docs/MIGRATION.md) · [测试、性能与限制](docs/TESTING.md) · [English](README.md)

Nuvora 源码采用 [MIT 许可](LICENSE)。[第三方许可与署名](docs/THIRD-PARTY.md)
