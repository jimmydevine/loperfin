ALTER TABLE recurring_transactions
    ADD COLUMN parent_id CHAR(36) NULL DEFAULT NULL,
    ADD CONSTRAINT fk_recurring_parent
        FOREIGN KEY (parent_id) REFERENCES recurring_transactions(id)
        ON DELETE SET NULL;
