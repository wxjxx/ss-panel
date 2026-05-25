CREATE TABLE IF NOT EXISTS backgrounds (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL,
    file_path TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_backgrounds_user_id ON backgrounds(user_id);
