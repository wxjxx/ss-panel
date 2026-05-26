ALTER TABLE icons ADD COLUMN IF NOT EXISTS hash VARCHAR(64);
CREATE UNIQUE INDEX IF NOT EXISTS idx_icons_user_hash ON icons(user_id, hash);
