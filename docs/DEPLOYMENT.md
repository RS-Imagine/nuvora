# 部署

## 从 GitHub 部署

### 使用已有 GitHub 仓库

通过 **Workers & Pages → Create application → GitHub** 选择已有的 Nuvora 仓库或 Fork。已有 Worker 的用户可以直接在该 Worker 的设置中连接仓库。 [导入已有 GitHub 仓库](https://dash.cloudflare.com/?to=/:account/workers-and-pages/create) · [更新已有 Worker](#为现有-worker-连接仓库)

### 从模板创建 GitHub 仓库

[![部署到 Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/RS-Imagine/nuvora)

按钮会在所选的 GitHub 账号中创建一个仓库，并部署新的 Worker。为新仓库选择该 GitHub 账号内尚未使用的名字。

### 部署设置

首次操作时按提示授权 Cloudflare Workers & Pages 访问仓库。如账号还未启用 R2，按 Cloudflare 提示启用。

| 设置 | 建议值 |
| --- | --- |
| 生产分支和项目根目录 | `main` 和 `/` |
| Worker 名称 | `nuvora` |
| R2 桶和绑定 | 私有桶 `nuvora-storage`，绑定 `STORAGE` |
| 构建命令 | `npm run build` |
| 部署命令 | `npm run deploy` |
| Node.js | `.node-version` 固定为 `24.19.0` |

部署入口从 `package.json` 识别构建和部署命令，从 `wrangler.jsonc` 识别资源，从 `.dev.vars.example` 识别 `SETUP_TOKEN`。如果在同一 Cloudflare 账号另建测试站点，为测试站点选择独立的 Worker 名称和私有 R2 桶。绑定名保持 `STORAGE`。

用密码管理器生成 `SETUP_TOKEN`，也可以用 `openssl rand -hex 32` 生成。通过按钮部署时填写表单中的 Secret。导入已有仓库时，可在 Worker 的 **Settings → Variables and Secrets** 中添加该运行时 Secret。它允许的长度是 16 至 128 字节。

构建成功后打开 Worker 的 HTTPS 地址，在 `/studio/` 使用同一个 `SETUP_TOKEN` 创建管理员。Studio 会从访问地址设置初始 Canonical origin。发布第一篇文章后，可查看首页、`/feed.xml` 和 `/sitemap.xml`。

[Cloudflare 部署按钮](https://developers.cloudflare.com/workers/platform/deploy-buttons/) · [Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/) · [Worker Secrets](https://developers.cloudflare.com/workers/configuration/secrets/)

## 为现有 Worker 连接仓库

在当前 Worker 的 **Settings → Builds → Connect** 中选择自己的 Nuvora 仓库。选择生产分支并检查已检测到的构建和部署命令。将仓库中的 Worker 名称和 R2 桶名设为现有部署使用的值。

[连接现有 Worker](https://developers.cloudflare.com/workers/ci-cd/builds/#connect-an-existing-worker)

## 使用 Wrangler 部署

使用开发指南中的工具链。将 `wrangler.jsonc` 中的 Worker 和 R2 桶指向自己的部署，并在 Worker 上设置 `SETUP_TOKEN`。本地检查打包后，登录 Wrangler 并运行 `cargo xtask deploy`。

```sh
npm ci
cargo xtask deploy --dry-run
```

[本地开发](DEVELOPMENT.md) · [Wrangler 配置](https://developers.cloudflare.com/workers/wrangler/configuration/)

## 更新与数据保护

部署更新与发布内容分离。Studio 和 Worker 会校验本次发布的模板指纹。在 Publishing 中使用 Update layout，可基于线上快照生成新模板。图片、旧版本源与已发布的内容寻址资源都由 R2 保留。备份与恢复通过 Studio 操作。较大的站点应同时保存独立的 R2 数据备份。

本地并发与 ETag 测试使用 Wrangler 的 R2 模拟器。线上 CPU、请求配额、出站延迟和实际部署成本需要用独立预发布环境测量。

[Worker 运行限制](https://developers.cloudflare.com/workers/platform/limits/)
