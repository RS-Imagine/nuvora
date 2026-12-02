# 架构

Reader、Studio 和 Worker 是同一 Cargo 工作空间内的独立编译入口。Dioxus 负责组件与渲染，Worker 通过 workers-rs 使用 Cloudflare bindings。Reader 与 Render 共用一个 crate，业务页面放在 `crates/render/src/pages.rs`。Studio 直接调用渲染 crate，发布无需加载第二份桥接 WASM。

| 模块 | 输入和职责 |
| --- | --- |
| `nuvora-core` | Serde 内容模型、Markdown、受限 MathML、固定地址、草稿校验及选择性发布规则。 |
| `nuvora-ui` | Dioxus RSX、颜色与基础令牌、原生控件、玻璃表面、布局和覆盖组件。 |
| `nuvora-render` | 由不可变快照生成 RSX HTML、发现文件与内容寻址资源。 |
| `nuvora-client` | 跨平台的 API 请求与响应、传输接口及 Web Fetch 实现。 |
| `nuvora-studio` 和 `apps/web` | Dioxus Signals、Router、账户、编辑及发布会话。单独构建浏览器目标。 |
| `nuvora-worker` | 鉴权、R2、API、发布验证及静态资源服务。渲染部分使用 Dioxus SSR。 |
| `apps/gallery` | 组件示例和交互验证。Gallery 的桌面特性独立于 Web。 |
| `xtask` | DX、Cargo、worker-build、Wrangler、测试和发布包的统一入口。 |

```mermaid
flowchart LR
    Studio[Studio RSX / WASM] --> Client
    Client --> Worker[Cloudflare Worker]
    Worker --> R2[私有 R2]
    Studio --> Render[RSX 静态渲染]
    Worker --> Render
    Render --> Core
    Render --> UI
    Studio --> UI
    Gallery --> UI
    R2 --> Worker --> Reader[静态 Reader]
```

## 发布

1. Studio 以 If-Match 保存草稿，并提交目标文章、短记、站点设置或排版操作。
2. Worker 从当前线上源复制快照，只合并指定的更改。首次发布的其它设置来自初始化时的站点数据。
3. Worker 写入不可变源，再用 R2 条件写入登记 30 分钟有效的发布任务。两个任务不能共享同一个待发布槽位。
4. Studio 在浏览器中生成页面和 BLAKE3 摘要。内容未变时只发送路由和摘要。Worker 对每个文件重算规范输出，校验路由、摘要和可选上传字节，完成内容存储后写入凭据。
5. 所有预期路由各有一份凭据后，Worker 写入版本清单。版本指针、待发布任务和近期历史在单个带 ETag 的对象中写入。取消和提交争用同一条条件写入。
6. 公开请求沿当前指针读取清单。撤销是新发布，保留编辑稿。浏览器可在有效期内重新载入任务并继续。旧的主题和脚本按摘要保留，旧源码和页面清单留在私有桶。

| R2 路径 | 内容 |
| --- | --- |
| `private/account.json`,`private/sessions/` | 单账户凭据与会话，后台授权访问。 |
| `private/drafts.json` | 草稿、待发布设置、媒体目录及修订号，一个条件写入边界。 |
| `private/media/` | 通过类型、大小和像素检查的原图。公开图片仅在当前版引用时可访问。 |
| `private/publication.json` | 当前版本、待发布任务、近期历史和防止回退到相同 ETag 的序号。 |
| `private/releases/<id>/` | 源、验证凭据和完整清单。 |
| `published/assets/` 与 `published/blobs/` | 内容寻址的主题、脚本和发布文件。只能通过 Worker 的受控路径访问。 |

原生与 WASM 从同一组输入计算模板指纹。构建脚本包含 Core、UI、Render、相关样式与图标、Reader 运行时、工具链声明及锁文件。Reader 的 CSS 和 JS 使用内容寻址 URL。文档最外层使用固定的 HTML 文档封装，RSX 渲染 head 和 body。

[静态渲染决策](adr/0001-static-reader.md) · [Cloudflare R2 一致性](https://developers.cloudflare.com/r2/reference/consistency/)

## 跨平台

Core、Render、UI 均可作为原生 Rust 库使用。浏览器 Fetch、Cookie 交互、文件保存与偏好存储集中在 Client 和 Studio 的浏览器适配层。引入移动端和桌面端应用前，先验证平台 WebView、字体、IME 和对话框，再实现安全凭据、系统文件、分享及生命周期适配。原生登录需要单独设计和审计。

下一阶段先在常规 Linux 会话复跑 Gallery，再补齐 Windows WebView2 和 macOS WKWebView 的组件截图与键盘验证。通过字体、焦点、输入法和透明度检查后，新增桌面 Studio 入口，接入系统文件选择、窗口状态和凭据存储。移动端从同一 Core、UI 和 Client 接入 Android 与 iOS 的系统导航、相册、分享和生命周期。原生 API 认证需独立审计，验收以真机编辑、离线恢复和发布流程为准。
