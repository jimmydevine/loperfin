CREATE TABLE asset_history (
    id          CHAR(36)       NOT NULL PRIMARY KEY,
    asset_id    CHAR(36)       NOT NULL,
    value       DECIMAL(14,2)  NOT NULL,
    value_low   DECIMAL(14,2)  NULL,
    value_high  DECIMAL(14,2)  NULL,
    recorded_at DATETIME       NOT NULL,
    created_at  DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (asset_id) REFERENCES assets(id) ON DELETE CASCADE
);
CREATE INDEX idx_asset_history_asset ON asset_history (asset_id, recorded_at DESC);
