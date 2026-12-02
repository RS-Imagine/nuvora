# 部署

部署配置使用 `wrangler.jsonc`。第一次部署时，选择自己 Cloudflare 账户中的新 Worker 和新私有 R2 桶。将配置中的桶名改为自建的 Nuvora 桶。自定义域名应绑定 Worker。

## 验证产物

```sh
npm ci
cargo xtask deploy --dry-run
```

该命令校验本地构建、静态资产和 Worker 模块的打包。远端部署需要 Cloudflare 账号与适当的 Worker 及 R2 权限。

## 独立环境首次上线

在 Cloudflare 新建 R2 桶。保留桶私有访问设置，将桶作为 `STORAGE` 绑定到 Nuvora。按配置添加 `ASSETS` 与 `LOGIN_LIMITER`，将 `SETUP_TOKEN` 配置为 Worker Secret。口令应为独立生成的 16 至 128 字节随机值。

经目标环境核对后，使用 `cargo xtask deploy`。用 HTTPS 打开站点的 `/studio/` 完成初始化。在 Settings 中核对 Canonical origin 后发布网站设置，再发布文章。通过该 Worker 的地址检查 RSS、站点地图、文章及媒体。

[Wrangler 配置](https://developers.cloudflare.com/workers/wrangler/configuration/) · [Worker Secret](https://developers.cloudflare.com/workers/configuration/secrets/) · [私有 R2 bindings](https://developers.cloudflare.com/r2/api/workers/workers-api-reference/)

## 更新与数据保护

部署更新与发布内容分离。Studio 和 Worker 会校验本次发布的模板指纹。在 Publishing 中使用 Update layout，可基于线上快照生成新模板。图片、旧版本源与已发布的内容寻址资源都由 R2 保留。备份与恢复通过 Studio 操作。较大的站点应同时保存独立的 R2 数据备份。

本地并发与 ETag 测试使用 Wrangler 的 R2 模拟器。线上 CPU、请求配额、出站延迟和实际部署成本需要用独立预发布环境测量。

[Worker 运行限制](https://developers.cloudflare.com/workers/platform/limits/)
