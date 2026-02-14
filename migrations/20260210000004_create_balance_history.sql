CREATE TABLE balance_history (
    id          CHAR(36)       NOT NULL PRIMARY KEY,
    account_id  CHAR(36)       NOT NULL,
    balance     DECIMAL(14,2)  NOT NULL,
    recorded_at DATETIME       NOT NULL,
    created_at  DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (account_id) REFERENCES bank_accounts(id) ON DELETE CASCADE
);
CREATE INDEX idx_balance_history_account ON balance_history (account_id, recorded_at DESC);
