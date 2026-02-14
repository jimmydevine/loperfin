ALTER TABLE bank_accounts
    ADD COLUMN balance DECIMAL(14,2) NULL,
    ADD COLUMN available_balance DECIMAL(14,2) NULL,
    ADD COLUMN balance_date DATETIME NULL;
