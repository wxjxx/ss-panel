import Dexie, { type Table } from 'dexie';
import type { DataSource } from './interface';
import type { NavItem, Category, IconEntry, DataSourceCapabilities } from '../types';

class SSDatabase extends Dexie {
  items!: Table<NavItem, string>;
  categories!: Table<Category, string>;
  icons!: Table<IconEntry, string>;

  constructor() {
    super('SSPanel');
    this.version(2).stores({
      items: 'id, categoryId, sortOrder, title, url',
      categories: 'id, sortOrder',
      icons: 'id, domain, createdAt',
    });
  }
}

export class LocalDataSource implements DataSource {
  private db: SSDatabase;

  constructor() {
    this.db = new SSDatabase();
  }

  async listItems(params?: { category?: string; search?: string }): Promise<NavItem[]> {
    if (params?.search) {
      const all = await this.db.items.orderBy('sortOrder').toArray();
      const q = params.search.toLowerCase();
      return all.filter(
        (item) =>
          item.title.toLowerCase().includes(q) ||
          item.url.toLowerCase().includes(q)
      );
    }

    if (params?.category) {
      return this.db.items.where('categoryId').equals(params.category).sortBy('sortOrder');
    }

    return this.db.items.orderBy('sortOrder').toArray();
  }

  async createItem(item: Omit<NavItem, 'id' | 'createdAt' | 'updatedAt'>): Promise<NavItem> {
    const now = new Date().toISOString();
    const newItem: NavItem = {
      ...item,
      id: crypto.randomUUID(),
      createdAt: now,
      updatedAt: now,
      sortOrder: item.sortOrder ?? 0,
    };
    await this.db.items.put(newItem);
    return newItem;
  }

  async updateItem(id: string, patch: Partial<NavItem>): Promise<NavItem> {
    const existing = await this.db.items.get(id);
    if (!existing) throw new Error('Item not found');

    const updated: NavItem = {
      ...existing,
      ...patch,
      id: existing.id,
      updatedAt: new Date().toISOString(),
    };
    await this.db.items.put(updated);
    return updated;
  }

  async deleteItem(id: string): Promise<void> {
    await this.db.items.delete(id);
  }

  async reorderCategories(orders: { id: string; sortOrder: number }[]): Promise<void> {
    await this.db.transaction('rw', this.db.categories, async () => {
      for (const { id, sortOrder } of orders) {
        await this.db.categories.update(id, { sortOrder });
      }
    });
  }

  async reorderItems(orders: { id: string; sortOrder: number }[]): Promise<void> {
    await this.db.transaction('rw', this.db.items, async () => {
      for (const { id, sortOrder } of orders) {
        await this.db.items.update(id, {
          sortOrder,
          updatedAt: new Date().toISOString(),
        });
      }
    });
  }

  async listCategories(): Promise<Category[]> {
    return this.db.categories.orderBy('sortOrder').toArray();
  }

  async createCategory(c: Omit<Category, 'id'>): Promise<Category> {
    const newCat: Category = {
      ...c,
      id: crypto.randomUUID(),
      sortOrder: c.sortOrder ?? 0,
    };
    await this.db.categories.put(newCat);
    return newCat;
  }

  async updateCategory(id: string, patch: Partial<Category>): Promise<Category> {
    const existing = await this.db.categories.get(id);
    if (!existing) throw new Error('Category not found');

    const updated: Category = { ...existing, ...patch, id: existing.id };
    await this.db.categories.put(updated);
    return updated;
  }

  async deleteCategory(id: string): Promise<void> {
    await this.db.transaction('rw', this.db.items, this.db.categories, async () => {
      await this.db.items.where('categoryId').equals(id).modify({ categoryId: undefined });
      await this.db.categories.delete(id);
    });
  }

  async exportAll(): Promise<Blob> {
    const categories = await this.db.categories.toArray();
    const items = await this.db.items.toArray();
    const json = JSON.stringify({ categories, items }, null, 2);
    return new Blob([json], { type: 'application/json' });
  }

  async importAll(data: Blob): Promise<void> {
    const text = await data.text();
    const { categories, items } = JSON.parse(text);

    await this.db.transaction('rw', this.db.items, this.db.categories, async () => {
      await this.db.categories.clear();
      await this.db.items.clear();

      for (const c of categories) {
        await this.db.categories.put(c);
      }
      for (const item of items) {
        await this.db.items.put(item);
      }
    });
  }

  // Icon operations
  async listIcons(): Promise<IconEntry[]> {
    return this.db.icons.orderBy('createdAt').reverse().toArray();
  }

  async addIcon(icon: Omit<IconEntry, 'id' | 'createdAt'>): Promise<IconEntry> {
    const entry: IconEntry = {
      ...icon,
      id: crypto.randomUUID(),
      createdAt: new Date().toISOString(),
    };
    await this.db.icons.put(entry);
    return entry;
  }

  async deleteIcon(id: string): Promise<void> {
    await this.db.icons.delete(id);
  }

  async getIconByDomain(domain: string): Promise<IconEntry | undefined> {
    return this.db.icons.where('domain').equals(domain).first();
  }

  async capabilities(): Promise<DataSourceCapabilities> {
    return { auth: false, importExport: true };
  }
}
