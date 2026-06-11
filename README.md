# SS Panel

SS Panel 是一个自托管、离线优先的 Chrome 新标签页导航面板。它把书签、分类、图标、背景和搜索集中到一个可拖拽管理的面板里，默认使用浏览器本地 IndexedDB 存储，也可以连接自托管 Rust 后端实现多设备同步、账号管理和素材上传。

## 功能特性

- Chrome 新标签页替换：打开新标签页即进入导航面板。
- 本地优先：无需后端即可使用，数据保存在浏览器 IndexedDB。
- 可选远程同步：通过 Rust + PostgreSQL 后端同步分类、书签、图标和背景。
- 账号体系：用户名/密码登录、JWT access token、refresh token、验证码失败保护、管理员用户管理。
- 书签管理：新增、编辑、删除、拖拽排序、分类排序、分类布局配置。
- 数据工具：JSON 导入导出、Sun-Panel JSON 导入、Chrome 书签导入、一键清空书签。
- 图标与背景：自动抓取 favicon、图标库、本地上传、Bing 壁纸和自定义背景。
- 发布流程：GitHub Actions 可构建后端镜像、打包扩展、创建 GitHub Release，并可选 SSH 部署。

## 项目结构

```text
ss-panel/
├── extension/                 # Chrome 扩展，Vue 3 + Vite
│   ├── src/
│   │   ├── core/              # Store、数据源、认证请求封装
│   │   ├── newtab/            # 新标签页入口
│   │   ├── popup/             # 扩展弹窗入口
│   │   ├── settings/          # 设置页和管理界面
│   │   ├── service-worker/    # Chrome 扩展后台脚本
│   │   └── ui/                # 复用 UI 组件
│   └── scripts/               # 前端校验和测试脚本
├── server/                    # 可选后端，Rust + axum + sqlx
│   ├── migrations/            # PostgreSQL 数据库迁移
│   └── src/                   # API、认证、导入导出、上传、背景等模块
├── docs/                      # 设计文档和隐私政策
├── docker-compose.yml         # 后端容器部署示例
└── .github/workflows/         # GitHub Actions 发布流程
```

## 环境要求

- Chrome 或 Chromium 系浏览器。
- Node.js 20+，用于构建扩展。
- Rust 1.87+，用于本地运行后端。
- PostgreSQL 13+，用于远程同步后端。
- Docker，可选，用于容器化部署后端。

## 安装与使用

### 1. 构建 Chrome 扩展

```bash
cd extension
npm ci
npm run build
```

构建产物会生成在 `extension/dist/`。

### 2. 加载到 Chrome

1. 打开 `chrome://extensions/`。
2. 开启右上角「开发者模式」。
3. 点击「加载已解压的扩展程序」。
4. 选择 `extension/dist/`。
5. 打开新标签页开始使用。

默认数据源是本地存储，不需要后端。需要多设备同步时，再按下方部署后端并在扩展设置中切换到远程模式。

## 后端部署

后端只负责远程同步、认证、素材上传和部分在线抓取能力。纯本地使用扩展时可以跳过这一节。

### 方式一：本地运行

1. 准备数据库：

```bash
createdb sspanel
```

2. 配置环境变量：

```bash
cd server
cp .env.example .env
```

编辑 `server/.env`：

```env
DATABASE_URL=postgres://sspanel:sspanel@localhost:5432/sspanel
JWT_SECRET=change-me-to-a-long-random-string
HOST=0.0.0.0
PORT=3000
```

3. 启动后端：

```bash
cargo run
```

启动时会自动执行 `server/migrations/` 下的数据库迁移。首次启动且用户表为空时，会创建默认管理员账号 `admin` / `admin123`，上线前必须立即登录并修改密码。

### 方式二：Docker Compose

`docker-compose.yml` 默认引用 GHCR 镜像占位。发布自己的镜像后，通过环境变量指定镜像和后端配置：

```bash
export SS_PANEL_IMAGE=ghcr.io/<owner>/<repo>-server:latest
export DATABASE_URL=postgres://user:pass@postgres-host:5432/sspanel
export JWT_SECRET="$(openssl rand -hex 32)"
docker compose up -d
```

容器会监听 `3000` 端口，并把上传文件保存到当前目录的 `data/`。

### 连接扩展到后端

1. 打开扩展设置页。
2. 在后端地址中填入后端 URL，例如 `https://panel.example.com` 或 `http://localhost:3000`。
3. 将数据源切换为远程服务器。
4. 使用账号密码登录。登录成功后，扩展会自动保存 access token、refresh token，并在过期前自动刷新。

## GitHub 发布流程

仓库包含 [.github/workflows/release.yml](.github/workflows/release.yml)。推送 `v*` 标签时会自动：

1. 构建 `server/` Docker 镜像。
2. 推送镜像到 `ghcr.io/<owner>/<repo>-server`。
3. 构建并打包 Chrome 扩展为 `ss-panel-extension.zip`。
4. 创建或更新 GitHub Release，并上传扩展包。
5. 如果配置了部署 secrets，则通过 SSH 拉取最新镜像并重启服务。

常用发布命令：

```bash
git tag v0.1.2
git push origin v0.1.2
```

可选部署 secrets：

| Secret | 说明 |
| --- | --- |
| `DEPLOY_HOST` | SSH 主机 |
| `DEPLOY_USER` | SSH 用户 |
| `DEPLOY_KEY` | SSH 私钥 |
| `DEPLOY_PATH` | 服务器上的 compose 目录，默认 `/opt/ss-panel` |
| `GHCR_USER` | GHCR 登录用户，默认 GitHub actor |
| `GHCR_TOKEN` | GHCR 登录 token，默认使用 `GITHUB_TOKEN` |
| `PUSH_URL` | 部署成功后的可选通知 webhook |

## 开发与调试

### 前端开发

```bash
cd extension
npm ci
npm run dev
```

Vite dev server 适合调试页面和组件。Chrome 扩展实际加载仍建议使用 `npm run build` 后的 `extension/dist/`，修改后需要在 `chrome://extensions/` 手动刷新扩展。

常用检查：

```bash
cd extension
npm run build
npm run test:policy
node scripts/test-auth-refresh.mjs
node scripts/test-bookmark-import.mjs
node scripts/test-clear-bookmarks.mjs
```

### 后端开发

```bash
cd server
cp .env.example .env
cargo run
```

常用检查：

```bash
cd server
cargo check
cargo build
```

健康检查：

```bash
curl http://localhost:3000/health
```

登录调试：

```bash
curl -X POST http://localhost:3000/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"admin123"}'
```

拿到 `token` 后可访问受保护接口：

```bash
curl http://localhost:3000/api/auth/me \
  -H "Authorization: Bearer <token>"
```

## API 概览

除公开认证接口和健康检查外，业务接口需要 `Authorization: Bearer <token>`。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/health` | 健康检查 |
| `GET` | `/api/auth/captcha` | 获取验证码 |
| `POST` | `/api/auth/login` | 登录，返回 access token、refresh token、过期时间和角色 |
| `POST` | `/api/auth/refresh` | 刷新 access token |
| `GET` | `/api/auth/me` | 当前用户信息 |
| `PUT` | `/api/auth/password` | 修改当前用户密码 |
| `GET/POST` | `/api/categories` | 分类列表、新建分类 |
| `PUT/DELETE` | `/api/categories/{id}` | 更新、删除分类 |
| `PATCH` | `/api/categories/reorder` | 分类排序 |
| `GET/POST` | `/api/items` | 书签列表、新建书签 |
| `PUT/DELETE` | `/api/items/{id}` | 更新、删除书签 |
| `PATCH` | `/api/items/reorder` | 书签排序 |
| `GET` | `/api/export` | 导出数据 |
| `POST` | `/api/import` | 导入数据 |
| `POST` | `/api/upload` | 上传图标 |
| `GET/DELETE` | `/api/icons` | 图标库列表、删除图标 |
| `GET/POST` | `/api/backgrounds` | 背景列表、上传背景 |
| `DELETE` | `/api/backgrounds/{id}` | 删除背景 |
| `GET` | `/api/bing/wallpapers` | 获取 Bing 壁纸列表 |
| `POST` | `/api/bing/download` | 下载 Bing 壁纸 |
| `GET/POST` | `/api/admin/users` | 管理员用户列表、新建用户 |
| `PUT/DELETE` | `/api/admin/users/{id}` | 管理员更新、删除用户 |

## 安全建议

- 不要提交 `.env`、上传文件、构建产物或本地工具状态文件。
- 生产环境必须设置强随机 `JWT_SECRET`。
- 首次部署后立即修改默认管理员密码。
- 建议通过 HTTPS 暴露后端。
- 如果公开发布镜像，请确认 `DATABASE_URL`、`JWT_SECRET`、SSH 私钥和通知 webhook 都只放在 GitHub Secrets 或服务器环境变量中。

## 许可证

本项目基于 MIT 协议开源。完整许可文本见 [LICENSE](LICENSE)。
