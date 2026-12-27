"""Makes a small shop database. Usage: python3 -B make_db.py FILE"""
import sqlite3
import sys

db = sqlite3.connect(sys.argv[1])
db.executescript("""
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT NOT NULL, phone TEXT);
INSERT INTO customers VALUES (1, 'Bakery', '555 0101'), (2, 'Garage', '555 0102'), (3, 'Library', NULL);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer INTEGER NOT NULL, cents INTEGER NOT NULL);
INSERT INTO orders VALUES (1, 1, 1250), (2, 1, 900), (3, 2, 4000);
""")
