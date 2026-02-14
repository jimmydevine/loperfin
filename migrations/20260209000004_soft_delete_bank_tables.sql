ALTER TABLE bank_enrollments ADD COLUMN deleted_at DATETIME NULL;
ALTER TABLE bank_accounts ADD COLUMN deleted_at DATETIME NULL;
