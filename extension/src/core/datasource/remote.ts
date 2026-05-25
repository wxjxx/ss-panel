import type { DataSource } from './interface';
import type { NavItem, Category, DataSourceCapabilities } from '../types';

export class RemoteDataSource implements DataSource {
  private baseUrl: string;
  private getToken: () => string;

  constructor(baseUrl: string, getToken: () => string) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
    this.getToken = getToken;
  }

  private headers(): Record<string, string> {
    const h: Record<string, string> = { 'Content-Type': 'application/json' };
    const token = this.getToken();
    if (token) {
      h['Authorization'] = `Bearer ${token}`;
    }
    return h;
  }

  private async request<T>(path: string, options?: RequestInit): Promise<T> {
    const res = await fetch(`${this.baseUrl}${path}`, {
      ...options,
      headers: { ...this.headers(), ...(options?.headers as Record<string, string> ?? {}) },
    });
    if (!res.ok) {
      const body = await res.json().catch(() => ({}));
      throw new Error(body.error || `HTTP ${res.status}`);
    }
    if (res.status === 204) return undefined as T;
    return res.json();
  }

  async listItems(params?: { category?: string; search?: string }): Promise<NavItem[]> {
    const sp = new URLSearchParams();
    if (params?.category) sp.set('category', params.category);
    if (params?.search) sp.set('search', params.search);
    const qs = sp.toString();
    return this.request<NavItem[]>(`/api/items${qs ? '?' + qs : ''}`);
  }

  async createItem(item: Omit<NavItem, 'id' | 'createdAt' | 'updatedAt'>): Promise<NavItem> {
    return this.request<NavItem>('/api/items', {
      method: 'POST',
      body: JSON.stringify(item),
    });
  }

  async updateItem(id: string, patch: Partial<NavItem>): Promise<NavItem> {
    return this.request<NavItem>(`/api/items/${id}`, {
      method: 'PUT',
      body: JSON.stringify(patch),
    });
  }

  async deleteItem(id: string): Promise<void> {
    await this.request<void>(`/api/items/${id}`, { method: 'DELETE' });
  }

  async reorderItems(orders: { id: string; sortOrder: number }[]): Promise<void> {
    await this.request<void>('/api/items/reorder', {
      method: 'PATCH',
      body: JSON.stringify({ items: orders }),
    });
  }

  async reorderCategories(orders: { id: string; sortOrder: number }[]): Promise<void> {
    await this.request<void>('/api/categories/reorder', {
      method: 'PATCH',
      body: JSON.stringify({ items: orders }),
    });
  }

  async listCategories(): Promise<Category[]> {
    return this.request<Category[]>('/api/categories');
  }

  async createCategory(c: Omit<Category, 'id'>): Promise<Category> {
    return this.request<Category>('/api/categories', {
      method: 'POST',
      body: JSON.stringify(c),
    });
  }

  async updateCategory(id: string, patch: Partial<Category>): Promise<Category> {
    return this.request<Category>(`/api/categories/${id}`, {
      method: 'PUT',
      body: JSON.stringify(patch),
    });
  }

  async deleteCategory(id: string): Promise<void> {
    await this.request<void>(`/api/categories/${id}`, { method: 'DELETE' });
  }

  async exportAll(): Promise<Blob> {
    const data = await this.request<{ categories: Category[]; items: NavItem[] }>('/api/export');
    const json = JSON.stringify(data, null, 2);
    return new Blob([json], { type: 'application/json' });
  }

  async importAll(data: Blob): Promise<void> {
    const text = await data.text();
    const json = JSON.parse(text);
    await this.request<void>('/api/import', {
      method: 'POST',
      body: JSON.stringify(json),
    });
  }

  async capabilities(): Promise<DataSourceCapabilities> {
    return { auth: true, importExport: true };
  }
}
