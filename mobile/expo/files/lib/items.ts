import type { Item, Storage } from './storage';

export type { Item, Storage } from './storage';

export function createItems(storage: Storage) {
  return {
    async list(): Promise<Item[]> {
      const all = await storage.getAll();
      return [...all].sort((a, b) => b.createdAt - a.createdAt);
    },
    async add(text: string): Promise<Item> {
      const clean = text.trim();
      if (!clean) throw new Error('Write something first');
      return storage.add(clean);
    },
    async remove(id: string): Promise<void> {
      await storage.remove(id);
    },
  };
}
