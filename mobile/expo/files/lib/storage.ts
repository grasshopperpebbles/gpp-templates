/**
 * Where the app keeps its data. The phone version (storage.native.ts) uses a
 * database on the phone; the web version (storage.web.ts) uses the browser.
 * Metro picks the right file for you, so import from '@/lib/storage'.
 */
export type Item = { id: string; text: string; createdAt: number };

export interface Storage {
  getAll(): Promise<Item[]>;
  add(text: string): Promise<Item>;
  remove(id: string): Promise<void>;
}

// The real implementation is storage.native.ts or storage.web.ts.
export declare const storage: Storage;
