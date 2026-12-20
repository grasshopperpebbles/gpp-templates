import { createItems } from './items';
import type { Item, Storage } from './storage';

function memoryStorage(): Storage {
  let rows: Item[] = [];
  let clock = 1000;
  return {
    async getAll() {
      return [...rows];
    },
    async add(text) {
      const item = { id: `id-${clock}`, text, createdAt: clock++ };
      rows.push(item);
      return item;
    },
    async remove(id) {
      rows = rows.filter((r) => r.id !== id);
    },
  };
}

describe('items', () => {
  it('adds an item and lists it', async () => {
    const items = createItems(memoryStorage());
    await items.add('Milk');
    const all = await items.list();
    expect(all).toHaveLength(1);
    expect(all[0].text).toBe('Milk');
  });

  it('refuses empty or whitespace-only text', async () => {
    const items = createItems(memoryStorage());
    await expect(items.add('')).rejects.toThrow('Write something first');
    await expect(items.add('   ')).rejects.toThrow('Write something first');
    expect(await items.list()).toHaveLength(0);
  });

  it('removes only the chosen item', async () => {
    const items = createItems(memoryStorage());
    const milk = await items.add('Milk');
    await items.add('Eggs');
    await items.remove(milk.id);
    const all = await items.list();
    expect(all.map((i) => i.text)).toEqual(['Eggs']);
  });

  it('lists newest first', async () => {
    const items = createItems(memoryStorage());
    await items.add('First');
    await items.add('Second');
    await items.add('Third');
    expect((await items.list()).map((i) => i.text)).toEqual(['Third', 'Second', 'First']);
  });
});
