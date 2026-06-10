# Chrome Bookmarks Import and Auth Refresh Design

## Goal

Add one-click Chrome bookmark import in Data Management and make remote authentication recover automatically before access tokens expire.

## Confirmed Behavior

- Chrome bookmark import is append-only.
- Existing SS Panel data must not be cleared during Chrome import.
- Imported bookmarks are deduplicated by normalized URL.
- Chrome folders become SS Panel categories. Existing categories with the same name are reused.
- Folder-less or root-level Chrome bookmarks are imported without a category.
- The feature reads Chrome bookmarks only after the user clicks the import button.

## Frontend Design

- Add the `bookmarks` extension permission to both manifests.
- Add a small utility module that flattens the Chrome bookmark tree into import operations:
  - collect folders as category names
  - collect URL nodes as bookmark candidates
  - skip duplicate URLs already present in `store.items`
  - create missing categories before creating items
- Add `store.importChromeBookmarks()` so both settings surfaces can call one store action.
- Data Management gets a new button labeled `导入 Chrome 书签`.
- The button reports a compact result: created categories, imported bookmarks, skipped duplicates.

## Auth Design

- The backend keeps short-lived access tokens and issues longer-lived refresh tokens.
- Login response returns `token`, `refreshToken`, `expiresAt`, and `role`.
- Add `POST /api/auth/refresh` as a public route. It accepts `{ refresh_token }` and returns a fresh access token response.
- The frontend stores refresh token and expiry metadata with auth state.
- Add a store-owned `authFetch()` helper:
  - attach `Authorization: Bearer <token>`
  - refresh before requests when the token is near expiry
  - retry once on 401 after refresh
  - if refresh fails, clear auth and show the login gate in remote mode
- `RemoteDataSource` uses the helper instead of reading the raw token.

## Error Handling

- Chrome API absence or missing permission shows a user-facing error message in Data Management.
- Failed remote import keeps existing data unchanged except for records already created before the failure. This matches current remote create semantics.
- Refresh failure logs the user out locally and does not switch to local storage.

## Verification

- Unit tests cover Chrome bookmark merge planning and token refresh request behavior.
- Frontend build must pass.
- Existing policy test must be updated to accept the new `bookmarks` permission.
- Backend compile check must pass.
