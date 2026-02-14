CREATE TABLE IF NOT EXISTS teller_enrollments (
    id CHAR(36) NOT NULL PRIMARY KEY,
    user_id CHAR(36) NOT NULL,
    enrollment_id VARCHAR(255) NOT NULL,
    access_token VARCHAR(512) NOT NULL,
    institution_name VARCHAR(255) NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE KEY uq_enrollment (enrollment_id)
);

CREATE TABLE IF NOT EXISTS teller_accounts (
    id CHAR(36) NOT NULL PRIMARY KEY,
    user_id CHAR(36) NOT NULL,
    enrollment_id CHAR(36) NOT NULL,
    teller_account_id VARCHAR(255) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    account_type VARCHAR(50) NOT NULL,
    account_subtype VARCHAR(50) NOT NULL,
    institution_name VARCHAR(255) NOT NULL,
    last_four VARCHAR(4),
    status VARCHAR(50) NOT NULL DEFAULT 'open',
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (enrollment_id) REFERENCES teller_enrollments(id) ON DELETE CASCADE
);
