# 安全与数据边界

Nuvora 用一个私有 R2 桶保存源、账号、会话及待发布数据。公开文章、索引与图片的读取通过 Worker 路由及当前清单，图片须出现在当前版本的引用集合中。Studio 资产由 Worker 的静态资源绑定提供。备份和私有图片由认证过的 API 提供，并设置 `Cache-Control: no-store`。

## 账户和会话

初始化通过随机生成的 Worker Secret、来源校验和 R2 条件写入。新建或更换密码时，Nuvora 使用独立随机盐和 Web Crypto PBKDF2-SHA-256。迭代次数取 Cloudflare Workers 线上允许的 100,000 次，并随哈希保存。登录和初始化通过 Cloudflare Rate Limit binding 限制每个来源的尝试次数。

[Cloudflare Workerd 的 PBKDF2 实现](https://github.com/cloudflare/workerd/blob/main/src/workerd/api/crypto/pbkdf2.c%2B%2B) · [OWASP 密码存储指南](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)

会话包含独立的 256 位随机值和 CSRF token，会话索引只存摘要。Cookie 使用 `__Host-`、`Secure`、`HttpOnly`、`SameSite=Strict`。会话有效期为七天，账户修改会轮换账号版本。每日任务清理过期会话。

写接口检查精确 Origin 和 CSRF token。草稿、媒体目录、账户及发布指针通过 R2 条件更新处理并发。备份导入校验格式、BLAKE3 摘要、内容限制和图片元数据，以草稿版本检查为最终写入条件。它的作用域是草稿和待发布设置。

## 内容和发布

Markdown 原始 HTML 以文字处理。链接使用受控协议，图片限托管地址或 HTTPS/HTTP 资源。公式用有限展开的 KaTeX MathML。Worker 拒绝与可信渲染不同的 HTML、CSS、JS、XML 和 JSON 文件，提交前核对所有路由记录。Reader 使用只允许同源脚本和样式的 CSP。Studio 允许执行同源 WASM 和经过 Rust 生成的颜色样式。

上传校验图像类型、尺寸、像素和字节上限。当前支持 PNG、JPEG、GIF 与 WebP。媒体 ID 经内容摘要生成。单文件 Markdown 上限 128 KiB，图片上限 5 MiB，备份上限 24 MiB，发布上限 750 个文件。其他业务限制见源代码和测试记录。

## 问题报告

请通过维护者的私有安全报告渠道描述影响范围和受影响版本。复现所需的数据请使用合成样本。部署和日志应遵守独立 Nuvora 账户、绑定和密钥的最小权限范围。
