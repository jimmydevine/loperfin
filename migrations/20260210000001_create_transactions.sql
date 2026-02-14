CREATE TABLE transactions (
    id                      CHAR(36)       NOT NULL PRIMARY KEY,
    account_id              CHAR(36)       NOT NULL,
    provider_transaction_id VARCHAR(512)   NOT NULL,
    amount                  DECIMAL(14,2)  NOT NULL,
    posted_at               DATE           NULL,
    transacted_at           DATE           NULL,
    description             VARCHAR(1024)  NOT NULL DEFAULT '',
    payee                   VARCHAR(512)   NULL,
    memo                    VARCHAR(1024)  NULL,
    status                  VARCHAR(20)    NOT NULL DEFAULT 'posted',
    provider                VARCHAR(20)    NOT NULL,
    created_at              DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (account_id) REFERENCES bank_accounts(id) ON DELETE CASCADE,
    UNIQUE KEY uq_provider_txn (account_id, provider_transaction_id)
);

CREATE INDEX idx_txn_account_posted ON transactions (account_id, posted_at DESC);
