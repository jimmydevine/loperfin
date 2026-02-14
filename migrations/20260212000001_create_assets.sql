CREATE TABLE assets (
    id              CHAR(36)       NOT NULL PRIMARY KEY,
    user_id         CHAR(36)       NOT NULL,
    name            VARCHAR(255)   NOT NULL,
    asset_type      VARCHAR(20)    NOT NULL,

    -- Property fields
    address         VARCHAR(512)   NULL,
    city            VARCHAR(255)   NULL,
    state           CHAR(2)        NULL,
    zip             VARCHAR(10)    NULL,

    -- Automobile fields
    vin             VARCHAR(17)    NULL,
    year            INT            NULL,
    make            VARCHAR(255)   NULL,
    model           VARCHAR(255)   NULL,
    trim_level      VARCHAR(255)   NULL,
    mileage         INT            NULL,

    -- Valuation
    current_value   DECIMAL(14,2)  NULL,
    value_low       DECIMAL(14,2)  NULL,
    value_high      DECIMAL(14,2)  NULL,
    last_valued_at  DATETIME       NULL,

    -- Metadata
    deleted_at      DATETIME       NULL,
    created_at      DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      DATETIME       NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX idx_assets_user ON assets (user_id, deleted_at);
