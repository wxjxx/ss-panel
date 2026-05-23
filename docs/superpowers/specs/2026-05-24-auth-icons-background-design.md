# SS Panel — Auth, Icons & Background System Design

## Overview

Three independent subsystems built on the existing Vue 3 + Rust/axum architecture:

1. **Auth & User System** — Login with CAPTCHA, JWT + RBAC, admin user management
2. **Icon System** — Auto-fetch favicons, icon library with custom uploads
3. **Background System** — Preset/custom backgrounds, glass/blur toggle

---

## Subsystem A: Auth & User System

### Backend Changes

#### DB Migration

```sql
ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'user';
ALTER TABLE users ADD COLUMN disabled BOOLEAN NOT NULL DEFAULT FALSE;
-- role: 'admin' | 'user'
```

#### JWT Claims

```rust
pub struct Claims {
    pub sub: String,  // user_id
    pub role: String, // "admin" | "user"
    pub exp: usize,
}
```

#### CAPTCHA

- Use `captcha` crate for Rust
- `GET /api/auth/captcha` — generates a CAPTCHA, stores code in-memory (`HashMap<String, String>` — captcha_id → code), returns `{ captcha_id, image: "data:image/png;base64,..." }`
- CAPTCHA code is single-use (consumed on verification attempt), expires after 5 minutes
- Login failure counter tracked by IP in-memory (`HashMap<String, (u32, Instant)>`), resets on successful login or after 15 min cooldown

#### API Routes

| Route | Auth | Description |
|---|---|---|
| `GET /api/auth/captcha` | None | Get CAPTCHA image + session key |
| `POST /api/auth/login` | None | Login, returns `{ token, role }`. Requires `captcha_key` + `captcha_code` if failures >= 3 |
| `GET /api/auth/me` | User | Returns current user `{ username, role }` |
| `PUT /api/auth/password` | User | Change own password `{ old_password, new_password }` |
| `GET /api/admin/users` | Admin | List all users |
| `POST /api/admin/users` | Admin | Create user `{ username, password, role }` |
| `PUT /api/admin/users/{id}` | Admin | Update user (role, disabled status, reset password) |
| `DELETE /api/admin/users/{id}` | Admin | Delete user (cannot delete self) |

#### First Admin Seed

- Startup check in `main.rs`: if `users` table is empty, auto-create default admin `admin` / `admin123` with role `admin`
- Log a warning on first creation: "No users found, created default admin (admin/admin123)"

#### AuthUser

- Update existing `AuthUser` struct to include `role: String`
- Middleware extracts `role` from JWT claims and includes it in `AuthUser`

#### Middleware

- Existing `auth_middleware` validates JWT and injects `AuthUser { user_id, role }`
- New `admin_middleware` checks `role == "admin"`, returns 403 otherwise

#### Login Request Body

```json
{
  "username": "admin",
  "password": "admin123",
  "captcha_key": "optional-session-key",
  "captcha_code": "optional"
}
```

#### Login Response

```json
{
  "token": "eyJhbGciOi...",
  "role": "admin"
}
```

### Frontend Changes

#### New Files

- `src/ui/LoginForm.vue` — Login card component (username, password, optional CAPTCHA)
- `src/ui/TopBar.vue` — Top navigation bar (logo, search, user avatar dropdown)
- `src/ui/Sidebar.vue` — Sidebar menu (used in settings page)
- `src/settings/UserManagement.vue` — User management panel (admin only)
- `src/settings/IconLibrary.vue` — Icon library management
- `src/settings/BackgroundSettings.vue` — Background settings

#### Modified Files

- `src/newtab/App.vue` — Show `LoginForm` when not authenticated, normal panel + `TopBar` when logged in
- `src/settings/App.vue` — Complete rewrite with sidebar layout, uses `selectedSection` ref for conditional rendering (no vue-router needed)
- `src/core/store.ts` — Add auth module (token, currentUser, role, login/logout)
- `src/core/types.ts` — Add auth-related types

#### Auth Flow in Store

```
store.auth.token (localStorage persisted)
store.auth.user (username, role)
store.auth.login(username, password, captcha?)
store.auth.logout()
store.auth.isAdmin (computed: role === 'admin')
store.auth.isLoggedIn (computed: !!token)
```

#### RemoteDataSource Change

- Constructor no longer takes `getToken` callback
- Instead reads `store.auth.token` or receives it via parameter from store

#### Settings Page Layout

```
+-------------------------------------------+
| Top Bar: SS Panel | 管理后台    [🔔] [👤] |
+----------+--------------------------------+
| Sidebar  | Content Area                    |
|          |                                 |
| 分类管理  | (routed by sidebar selection)   |
| 图标库   |                                 |
| 背景设置  |                                 |
| 数据管理  |                                 |
| -------- |                                 |
| 用户管理  | (admin only)                    |
| -------- |                                 |
| 退出登录  |                                 |
+----------+--------------------------------+
```

---

## Subsystem B: Icon System

### Auto-Fetch Favicon

When adding/editing a bookmark:
1. Extract domain from URL
2. Try `https://www.google.com/s2/favicons?domain=<domain>&sz=64` (Google service)
3. If Google fails (non-200), try `https://<domain>/favicon.ico`
4. Convert response to base64 data URL
5. Display in the icon preview area of the edit dialog

### Icon Library

- **Storage**: Local Dexie.js IndexedDB table `icons` + optional remote sync
  - `icons` table: `{ id, dataUrl, sourceUrl, domain, createdAt }`
- **Auto-cached**: Every auto-fetched favicon stored in the library
- **Custom upload**: User can upload PNG/SVG/ICO files (< 500KB), stored as base64
- **Management UI**: Grid view of all icons, click to select for a bookmark, delete to remove
- **Add bookmark flow**: When editing a bookmark, show "自动获取" button + "从图标库选择" link that opens icon picker

### Data Model

```typescript
interface IconEntry {
  id: string;
  dataUrl: string;      // base64
  sourceUrl?: string;   // original fetch URL
  domain?: string;      // extracted domain
  isCustom: boolean;    // user-uploaded vs auto-fetched
  createdAt: string;
}
```

### Backend Routes (optional, for remote sync)

| Route | Auth | Description |
|---|---|---|
| `GET /api/icons` | User | List user's icons |
| `POST /api/icons` | User | Upload icon |
| `DELETE /api/icons/{id}` | User | Delete icon |

---

## Subsystem C: Background System

### Storage

- Background settings in `localStorage` alongside other settings
- Custom background image stored as base64 in IndexedDB `settings` table

### Data Model

```typescript
interface BackgroundSettings {
  type: 'none' | 'preset' | 'custom';
  presetId?: string;          // preset identifier
  customDataUrl?: string;      // base64 of uploaded image
  glassEffect: boolean;        // enable/disable glass blur
  opacity: number;             // 0.2 - 1.0 (background opacity)
}
```

### Preset Backgrounds

Built-in presets (CSS gradients, no external images needed):
1. `gradient-ocean` — Blue-teal gradient
2. `gradient-sunset` — Orange-pink gradient
3. `gradient-forest` — Green gradient
4. `gradient-midnight` — Dark blue-purple gradient
5. `gradient-rose` — Light pink gradient
6. `gradient-neutral` — Warm gray gradient

### Glass Effect

When enabled, bookmark card area gets:
```css
.glass-panel {
  background: rgba(255, 255, 255, 0.25);
  backdrop-filter: blur(12px);
  border-radius: 16px;
  border: 1px solid rgba(255, 255, 255, 0.3);
}
```

Applied to: the main content container (below top bar), category section backgrounds, card hover states.

### Settings UI (Background Page)

```
+----------------------------------------+
| 背景设置                               |
|----------------------------------------|
| 背景类型: [预设背景] [自定义上传] [无]  |
|                                        |
| 预设背景 (click to select):            |
| [🟦] [🟧] [🟩] [🟪] [🩷] [🩶]        |
|                                        |
| --- or ---                             |
|                                        |
| 自定义上传: [选择文件] 预览: [img]      |
|                                        |
|----------------------------------------|
| 毛玻璃效果: [Toggle ON/OFF]            |
| 背景透明度: [========|====] 80%        |
+----------------------------------------+
```

---

## Implementation Order

1. **Auth backend** — DB migration, JWT role, CAPTCHA, login endpoint changes, admin CRUD
2. **Auth frontend** — LoginForm, store auth module, newtab auth gate
3. **Settings rewrite** — Sidebar layout, routing between sections
4. **User management** — Admin user CRUD UI
5. **Icon auto-fetch** — Favicon service integration in edit dialog
6. **Icon library** — IndexedDB table, management UI, icon picker
7. **Background system** — Presets, custom upload, glass effect, opacity
