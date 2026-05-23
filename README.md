# SS Panel

个人导航 Chrome 插件，替换新标签页为分类书签面板。前端 Vue 3 + TypeScript，后端 Rust (axum + PostgreSQL)。

## 功能

- 替换 Chrome 新标签页，展示分类书签网格
- 本地优先存储（IndexedDB），离线可用
- 可选后端同步，多设备共享数据
- 右键编辑/删除书签，行内 WYSIWYG 操作
- 全文搜索（标题 + URL）
- 拖拽排序 + 分类管理
- JSON 导入/导出

## 项目结构

```
ss-panel/
├── extension/          # Chrome 插件（Vue 3）
│   ├── src/
│   │   ├── newtab/     # 新标签页入口
│   │   ├── settings/   # 设置页入口
│   │   ├── core/       # 类型、DataSource 接口、Pinia Store
│   │   ├── ui/         # Vue 组件
│   │   └── service-worker/
│   └── dist/           # 构建产物
├── server/             # Rust 后端（可选）
│   ├── src/
│   │   ├── auth/       # JWT 认证
│   │   ├── nav/        # 书签 & 分类 CRUD
│   │   └── import/     # 导入导出
│   └── migrations/     # 数据库迁移
└── docs/               # 设计文档
```

## 快速开始

### 前置要求

- Node.js 18+
- Chrome 浏览器
- （可选）Rust 1.87+、PostgreSQL 13+

### 1. 构建插件

```bash
cd extension
npm install
npm run build
```

构建产物在 `extension/dist/` 目录。

### 2. 加载插件到 Chrome

1. 打开 Chrome，地址栏输入 `chrome://extensions/`
2. 开启右上角「开发者模式」
3. 点击「加载已解压的扩展程序」
4. 选择 `extension/dist/` 目录
5. 打开新标签页即可看到 SS Panel

插件默认使用本地 IndexedDB 存储，无需后端即可正常工作。

### 3. 启动后端（可选）

如需多设备同步，配置并启动 Rust 后端：

```bash
# 创建 PostgreSQL 数据库
createdb sspanel_db

# 配置环境变量
cd server
cp .env.example .env
# 编辑 .env 填入数据库连接信息

# 启动（自动运行数据库迁移）
cargo run --release
```

服务默认监听 `0.0.0.0:3000`。

然后在插件设置页（右键插件图标 → 选项）填入后端地址和 JWT Token，点击「Connect」即可切换到远程数据源。

## 后端 API

所有 `/api/*` 路径（除 `/api/auth/*`）需要 `Authorization: Bearer <token>` 请求头。

### 认证

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/auth/register` | 注册 `{"username","password"}` |
| POST | `/api/auth/login` | 登录，返回 `{"token"}` |

### 书签

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/items?category=&search=` | 列表，支持分类筛选和搜索 |
| POST | `/api/items` | 创建 |
| PUT | `/api/items/{id}` | 更新（部分字段） |
| DELETE | `/api/items/{id}` | 删除 |
| PATCH | `/api/items/reorder` | 批量排序 `{"items":[{"id","sortOrder"}]}` |

### 分类

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/categories` | 列表 |
| POST | `/api/categories` | 创建 |
| PUT | `/api/categories/{id}` | 更新 |
| DELETE | `/api/categories/{id}` | 删除 |

### 导入导出

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/export` | 导出全部数据（JSON） |
| POST | `/api/import` | 导入 JSON |

## 开发

```bash
# 前端开发（Vite HMR，但插件需手动刷新）
cd extension
npm run dev

# 后端开发
cd server
cargo run

# 前端类型检查
cd extension
npx vue-tsc --noEmit
```

## 技术栈

| 层 | 技术 |
|----|------|
| 框架 | Vue 3 (Composition API) + Pinia |
| 构建 | Vite 6 |
| 本地存储 | Dexie.js (IndexedDB) |
| 后端 | Rust + axum 0.8 + sqlx 0.8 |
| 数据库 | PostgreSQL |
| 认证 | JWT (HS256) + bcrypt |
