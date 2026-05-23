# SS Panel — Personal Navigation Chrome Extension

## Overview

A Chrome extension that replaces the new tab page with a personal navigation dashboard. Users manage categorized website links in a grid layout. Data lives locally (IndexedDB) by default, with optional sync to a self-hosted Rust backend.

## Product Decisions

| Decision | Choice |
|----------|--------|
| Product form | Chrome new tab override |
| Layout | Search bar + categorized card grids (vertical scroll) |
| Data storage | Local-first (IndexedDB), optional backend sync |
| Editing | Inline on new tab page (WYSIWYG) |
| Backend scope | CRUD + user auth + import/export |
| Category management | Moved to settings page (not on main view) |

## Architecture

```
Chrome Extension (Vue 3 + TypeScript)
  └─ DataSource interface (pluggable)
       ├─ LocalDataSource (IndexedDB)
       └─ RemoteDataSource (REST HTTP)
            │
            ▼ (optional)
Rust Backend (axum + sqlx + PostgreSQL)
```

Frontend is fully functional without the backend. When a backend URL is configured in settings, the extension can sync data.

---

## Frontend — Chrome Extension (Vue 3)

### Extension Structure (MV3)

```
extension/
├── manifest.json
├── src/
│   ├── newtab/              # New tab page (main UI)
│   │   ├── index.html
│   │   ├── main.ts
│   │   └── App.vue
│   ├── settings/            # Settings page (categories, backend config)
│   │   ├── index.html
│   │   ├── main.ts
│   │   └── App.vue
│   ├── service-worker/      # Background sync & messaging
│   │   └── index.ts
│   ├── core/
│   │   ├── types.ts         # NavItem, Category, Settings, DataSource
│   │   ├── datasource/
│   │   │   ├── interface.ts
│   │   │   ├── local.ts     # IndexedDB via Dexie.js
│   │   │   └── remote.ts    # fetch() to configured backend
│   │   └── store.ts         # Pinia store consuming DataSource
│   └── ui/
│       ├── SearchBar.vue
│       ├── CategorySection.vue
│       ├── NavCard.vue
│       ├── NavGrid.vue
│       └── EditDialog.vue
```

### Data Model

```typescript
interface NavItem {
  id: string;            // crypto.randomUUID()
  title: string;
  url: string;
  icon?: string;         // favicon URL or custom
  categoryId?: string;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

interface Category {
  id: string;
  name: string;
  sortOrder: number;
}
```

### DataSource Interface

```typescript
interface DataSource {
  listItems(params?: { category?: string; search?: string }): Promise<NavItem[]>;
  createItem(item: NavItem): Promise<NavItem>;
  updateItem(id: string, patch: Partial<NavItem>): Promise<NavItem>;
  deleteItem(id: string): Promise<void>;
  reorderItems(orders: { id: string; sortOrder: number }[]): Promise<void>;

  listCategories(): Promise<Category[]>;
  createCategory(c: Category): Promise<Category>;
  updateCategory(id: string, patch: Partial<Category>): Promise<Category>;
  deleteCategory(id: string): Promise<void>;

  exportAll(): Promise<Blob>;
  importAll(data: Blob): Promise<void>;

  capabilities(): Promise<{ auth: boolean; importExport: boolean }>;
}
```

LocalDataSource implements everything via Dexie.js (IndexedDB wrapper). RemoteDataSource translates to HTTP calls. The Pinia store depends only on the interface, switching implementations at runtime based on user settings.

### Page Layout

```
┌─────────────────────────────────────────────┐
│  🔍 Search bookmarks...           ⚙️  ⏺    │
├─────────────────────────────────────────────┤
│  📁 Work                            [+ Add] │
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐       │
│  │ 📧   │ │ 📋   │ │ 🗂️   │ │ 📅   │       │
│  │ Gmail│ │ Jira │ │ Drive│ │ Cal  │       │
│  └──────┘ └──────┘ └──────┘ └──────┘       │
├─────────────────────────────────────────────┤
│  📁 Learn                           [+ Add] │
│  ┌──────┐ ┌──────┐                         │
│  │ 📝   │ │ 🎓   │                         │
│  │Notion│ │Course│                         │
│  └──────┘ └──────┘                         │
├─────────────────────────────────────────────┤
│  📁 Entertainment                   [+ Add] │
│  ┌──────┐ ┌──────┐ ┌──────┐                │
│  │ ▶️   │ │ 🎵   │ │ 📺   │                │
│  │YouTube│ │Spotify│ │BiliBili│             │
│  └──────┘ └──────┘ └──────┘                │
└─────────────────────────────────────────────┘
```

- Top bar: search input (filters cards in real-time), gear icon (opens settings page), sync status indicator
- Sections: one per category, sorted by `sortOrder`
- Each section header: category name + `[+ Add]` button to add an item directly into that category
- Card grid: responsive columns, hover reveals edit/delete actions
- Unassigned items (no category) appear in a default section at the top
- Category creation/editing/deletion lives in the settings page, not the main view

### Interactions

- **Add item**: click `[+ Add]` on a section header → inline dialog with title, url, icon fields
- **Edit item**: right-click card or click edit icon on hover → edit dialog
- **Delete item**: right-click → confirm delete
- **Drag reorder**: drag cards within and across sections to reorder (updates `sortOrder`)
- **Search**: type in search bar → cards filter across all categories, empty sections hide
- **Settings page**: manage categories (CRUD), configure backend URL, login/register, import/export

### Chrome Extension Mechanics

- **manifest.json**: MV3, overrides `chrome_url_overrides.newtab`, permissions: `storage`
- **Service worker**: handles background sync when backend is configured, periodic sync of changes
- **Settings page**: separate HTML entry in manifest, navigated via gear icon or `chrome-extension://<id>/settings/index.html`

---

## Backend — Rust (axum)

### Project Structure

```
server/
├── Cargo.toml
├── .env.example
├── migrations/
│   └── 001_init.sql
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── error.rs
│   ├── db.rs
│   ├── auth/
│   │   ├── mod.rs
│   │   ├── middleware.rs
│   │   └── handler.rs
│   ├── nav/
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── handler.rs
│   │   └── dto.rs
│   └── import/
│       ├── mod.rs
│       └── handler.rs
```

### REST API

All endpoints return JSON. Authenticated endpoints require `Authorization: Bearer <token>`.

```
# Auth (public)
POST   /api/auth/register       { username, password } → { token }
POST   /api/auth/login          { username, password } → { token }

# Items (authenticated)
GET    /api/items               ?category=<id>&search=<q> → NavItem[]
POST   /api/items               NavItem JSON → NavItem
PUT    /api/items/:id           Partial NavItem → NavItem
DELETE /api/items/:id           204
PATCH  /api/items/reorder       [{ id, sortOrder }] → 200

# Categories (authenticated)
GET    /api/categories          → Category[]
POST   /api/categories          Category JSON → Category
PUT    /api/categories/:id      Partial Category → Category
DELETE /api/categories/:id      204

# Import/Export (authenticated)
GET    /api/export              → JSON file download
POST   /api/import              multipart JSON file → { imported: number }
```

### Database (PostgreSQL)

```sql
CREATE TABLE users (
  id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  username   TEXT NOT NULL UNIQUE,
  password   TEXT NOT NULL,              -- bcrypt hash
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE categories (
  id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE nav_items (
  id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  category_id UUID REFERENCES categories(id) ON DELETE SET NULL,
  title       TEXT NOT NULL,
  url         TEXT NOT NULL,
  icon        TEXT,
  sort_order  INTEGER NOT NULL DEFAULT 0,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_categories_user ON categories(user_id);
CREATE INDEX idx_nav_items_user ON nav_items(user_id);
CREATE INDEX idx_nav_items_category ON nav_items(category_id);
```

### Tech Stack

| Layer | Crate |
|-------|-------|
| Web framework | axum |
| SQL toolkit | sqlx (compile-time checked queries) |
| Database | PostgreSQL |
| Auth | jsonwebtoken + bcrypt |
| Serialization | serde + serde_json |
| Migrations | sqlx migrate |
| Config | dotenvy + envy |

### Error Handling

Unified `AppError` enum implementing `IntoResponse`:

- `AuthError` → 401
- `NotFound` → 404
- `ValidationError(String)` → 422
- `DatabaseError(sqlx::Error)` → 500
- All errors return `{ "error": "message" }` JSON body

### Auth Flow

1. User registers/logs in → server returns JWT (expires 7 days)
2. Client stores token in extension storage
3. All subsequent requests include `Authorization: Bearer <token>`
4. Middleware extracts user ID from JWT claims and injects into request extensions
5. Handlers use the authenticated user ID to scope all queries

---

## Data Sync Strategy

When both local and remote data sources are configured:

1. **Initial sync**: on first connect, pull all remote data into local IndexedDB
2. **Incremental push**: changes made locally while connected push to backend immediately
3. **Conflict resolution**: last-write-wins based on `updatedAt` timestamp
4. **Offline queue**: changes made while offline queue in IndexedDB, pushed on reconnect
5. **Sync indicator**: icon in top bar shows sync status (synced / pending / error / offline)

---

## Scope Boundaries

### In scope
- Chrome extension with new tab override
- Vue 3 + TypeScript + Pinia frontend
- IndexedDB local storage via Dexie.js
- Pluggable DataSource interface
- Rust axum backend with PostgreSQL
- JWT auth (register, login)
- Nav items CRUD, categories CRUD
- JSON import/export
- Search filtering
- Drag-to-reorder
- Settings page for categories and backend config

### Out of scope (future)
- Team/shared navigation collections
- Browser bookmarks auto-sync
- Favicon auto-fetch service
- Analytics/click tracking
- Admin panel
- OAuth / social login
