import type { Item, Storage } from './storage';

export type { Item, Storage } from './storage';

const KEY = 'items';

function read(): Item[] {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? '[]') as Item[];
  } catch {
    return [];
  }
}

function write(items: Item[]) {
  localStorage.setItem(KEY, JSON.stringify(items));
}

export const storage: Storage = {
  async getAll() {
    return read().sort((a, b) => b.createdAt - a.createdAt);
  },
  async add(text) {
    const item: Item = {
      id: `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`,
      text,
      createdAt: Date.now(),
    };
    write([...read(), item]);
    return item;
  },
  async remove(id) {
    write(read().filter((i) => i.id !== id));
  },
};
