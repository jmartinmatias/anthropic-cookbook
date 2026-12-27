-- A customer can have several phone numbers, so they get a table of their own.
CREATE TABLE phones (customer INTEGER NOT NULL, phone TEXT NOT NULL);
CREATE TABLE slim (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
INSERT INTO slim SELECT id, name FROM customers;
DROP TABLE customers;
ALTER TABLE slim RENAME TO customers;
