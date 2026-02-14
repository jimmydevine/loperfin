ALTER TABLE teller_enrollments RENAME TO bank_enrollments;
ALTER TABLE bank_enrollments ADD COLUMN provider VARCHAR(20) NOT NULL DEFAULT 'teller';
ALTER TABLE bank_enrollments ADD COLUMN item_id VARCHAR(255) NULL;

ALTER TABLE teller_accounts RENAME TO bank_accounts;
ALTER TABLE bank_accounts
    CHANGE teller_account_id provider_account_id VARCHAR(255) NOT NULL,
    ADD COLUMN provider VARCHAR(20) NOT NULL DEFAULT 'teller';

ALTER TABLE bank_accounts DROP INDEX teller_account_id;
ALTER TABLE bank_accounts ADD UNIQUE KEY uq_provider_account (provider_account_id);
