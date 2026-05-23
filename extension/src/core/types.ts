export interface NavItem {
  id: string;
  title: string;
  url: string;
  icon?: string;
  categoryId?: string;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface Category {
  id: string;
  name: string;
  sortOrder: number;
}

export interface Settings {
  backendUrl: string;
  token: string;
  dataSource: 'local' | 'remote';
}

export interface DataSourceCapabilities {
  auth: boolean;
  importExport: boolean;
}
