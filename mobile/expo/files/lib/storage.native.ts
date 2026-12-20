import * as SQLite from 'expo-sqlite';
import type { Item, Storage } from './storage';

export type { Item, Storage } from './storage';

let dbPromise: Promise<SQLite.SQLiteDatabase> | null = null;

function getDb() {
  if (!dbPromise) {
    dbPromise = (async () => {
      const db = await SQLite.openDatabaseAsync('app.db');
      await db.execAsync(
        'CREATE TABLE IF NOT EXISTS items (id TEXT PRIMARY KEY NOT NULL, text TEXT NOT NULL, createdAt INTEGER NOT NULL);'
      );
      return db;
    })();
  }
  return dbPromise;
}

export const storage: Storage = {
  async getAll() {
    const db = await getDb();
    return db.getAllAsync<Item>('SELECT id, text, createdAt FROM items ORDER BY createdAt DESC');
  },
  async add(text) {
    const db = await getDb();
    const item: Item = {
      id: `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`,
      text,
      createdAt: Date.now(),
    };
    await db.runAsync('INSERT INTO items (id, text, createdAt) VALUES (?, ?, ?)', [
      item.id,
      item.text,
      item.createdAt,
    ]);
    return item;
  },
  async remove(id) {
    const db = await getDb();
    await db.runAsync('DELETE FROM items WHERE id = ?', [id]);
  },
};
