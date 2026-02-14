CREATE TABLE account_subtypes (
    name VARCHAR(50) NOT NULL PRIMARY KEY
);

INSERT INTO account_subtypes (name) VALUES
    ('401k'),
    ('cash management'),
    ('cd'),
    ('checking'),
    ('credit card'),
    ('hsa'),
    ('ira'),
    ('money market'),
    ('mortgage'),
    ('savings'),
    ('student'),
    ('unknown');
