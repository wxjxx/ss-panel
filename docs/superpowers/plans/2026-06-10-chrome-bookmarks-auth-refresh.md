# Chrome Bookmarks Import and Auth Refresh Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add append-only Chrome bookmark import and automatic access-token refresh.

**Architecture:** Keep Chrome import planning in a pure frontend utility and expose it through the Pinia store. Add backend refresh-token issuing and a frontend authenticated fetch wrapper used by remote data access.

**Tech Stack:** Vue 3, Pinia, Chrome Extensions MV3, TypeScript, Rust axum, JWT.

---

## Files

- Modify: `extension/manifest.json` and `extension/public/manifest.json` for `bookmarks` permission.
- Create: `extension/src/utils/chromeBookmarks.ts` for pure import planning.
- Modify: `extension/src/core/types.ts` for auth and import result types.
- Modify: `extension/src/core/store.ts` for `authFetch`, refresh, and Chrome import.
- Modify: `extension/src/core/datasource/remote.ts` to use authenticated request function.
- Modify: `extension/src/ui/SettingsDialog.vue` and `extension/src/settings/App.vue` to add import button/status.
- Modify: `extension/scripts/assert-store-policy.mjs` for the new permission.
- Create: `extension/scripts/test-bookmark-import.mjs` and `extension/scripts/test-auth-refresh.mjs`.
- Modify: `server/src/auth/mod.rs`, `server/src/auth/middleware.rs`, `server/src/auth/handler.rs`, `server/src/main.rs` for refresh token support.

## Tasks

- [ ] Write failing frontend tests for Chrome bookmark merge planning and auth refresh retry.
- [ ] Implement the pure bookmark import planner and store action.
- [ ] Add UI controls and manifest permission.
- [ ] Add backend refresh response fields and `/api/auth/refresh`.
- [ ] Wire frontend login, refresh metadata, and authenticated fetch.
- [ ] Update remote datasource to use authenticated fetch.
- [ ] Run `npm run test:policy`, new script tests, `npm run build`, and `cargo check`.

## Self Review

- Spec coverage: Chrome import, append merge, dedupe, refresh-before-expiry, 401 retry, and login gate are all represented.
- Placeholder scan: no deferred behavior remains.
- Type consistency: frontend uses camelCase response fields; backend serde defaults match existing JSON naming plus explicit request field names where needed.
