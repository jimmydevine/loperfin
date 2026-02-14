CREATE TABLE budgets (
    id         CHAR(36)       NOT NULL PRIMARY KEY,
    user_id    CHAR(36)       NOT NULL,
    category   VARCHAR(255)   NOT NULL,
    amount     DECIMAL(14,2)  NOT NULL,
    created_at DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE KEY uk_user_category (user_id, category)
);
