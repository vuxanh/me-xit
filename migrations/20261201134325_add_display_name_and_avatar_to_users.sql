ALTER TABLE users
    ADD COLUMN display_name CHECK (char_length(display_name) BETWEEN 1 AND 50),
    ADD COLUMN avatar_image_id UUID REFERENCES images(id) ON DELETE SET NULL,
    ADD COLUMN updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE INDEX idx_users_avatar_image_id ON users(avatar_image_id);