ALTER TABLE bank_accounts
    ADD COLUMN last_synced_at DATETIME NULL,
    ADD COLUMN sync_status VARCHAR(20) NOT NULL DEFAULT 'idle';
