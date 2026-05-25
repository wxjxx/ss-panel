import type { NavItem, Category, DataSourceCapabilities } from '../types';

export interface DataSource {
  listItems(params?: { category?: string; search?: string }): Promise<NavItem[]>;
  createItem(item: Omit<NavItem, 'id' | 'createdAt' | 'updatedAt'>): Promise<NavItem>;
  updateItem(id: string, patch: Partial<NavItem>): Promise<NavItem>;
  deleteItem(id: string): Promise<void>;
  reorderItems(orders: { id: string; sortOrder: number }[]): Promise<void>;
  reorderCategories(orders: { id: string; sortOrder: number }[]): Promise<void>;

  listCategories(): Promise<Category[]>;
  createCategory(c: Omit<Category, 'id'>): Promise<Category>;
  updateCategory(id: string, patch: Partial<Category>): Promise<Category>;
  deleteCategory(id: string): Promise<void>;

  exportAll(): Promise<Blob>;
  importAll(data: Blob): Promise<void>;

  capabilities(): Promise<DataSourceCapabilities>;
}
