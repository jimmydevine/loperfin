CREATE TABLE recurring_transactions (
    id              CHAR(36)        NOT NULL PRIMARY KEY,
    user_id         CHAR(36)        NOT NULL,
    match_key       VARCHAR(500)    NOT NULL,
    description     VARCHAR(500)    NOT NULL,
    payee           VARCHAR(500),
    frequency       VARCHAR(20)     NOT NULL,
    min_amount      DECIMAL(14,2)   NOT NULL,
    max_amount      DECIMAL(14,2)   NOT NULL,
    avg_amount      DECIMAL(14,2)   NOT NULL,
    transaction_count INT           NOT NULL,
    last_seen       DATE,
    deleted_at      DATETIME        NULL,
    created_at      DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE KEY uq_recurring_user_key (user_id, match_key)
);
