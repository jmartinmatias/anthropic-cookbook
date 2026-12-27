-- A customer can have several phone numbers, so they get a table of their own.
CREATE TABLE phones (customer INTEGER NOT NULL, phone TEXT NOT NULL);
INSERT INTO phones SELECT id, phone FROM customers WHERE phone IS NOT NULL;
CREATE INDEX phones_of ON phones (customer);
