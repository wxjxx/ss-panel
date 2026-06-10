export interface NavItem {
  id: string;
  title: string;
  url: string;
  icon?: string;
  description?: string;
  categoryId?: string;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface Category {
  id: string;
  name: string;
  sortOrder: number;
  tileColumns?: number;
  tileSize?: 'small' | 'large';
}

export interface Settings {
  backendUrl: string;
  token: string;
  dataSource: 'local' | 'remote';
  openInNewTab?: boolean;
}

export interface DataSourceCapabilities {
  auth: boolean;
  importExport: boolean;
}

// Auth types
export interface AuthState {
  token: string | null;
  refreshToken: string | null;
  expiresAt: number | null;
  username: string | null;
  role: string | null;
}

export interface LoginResponse {
  token: string;
  refreshToken: string;
  expiresAt: number;
  role: string;
}

export interface MeResponse {
  username: string;
  role: string;
}

export interface CaptchaData {
  captcha_id: string;
  image: string;
}

export interface UserInfo {
  id: string;
  username: string;
  role: string;
  disabled: boolean;
  createdAt: string;
}

export interface ChromeBookmarkImportResult {
  createdCategories: number;
  importedItems: number;
  skippedDuplicates: number;
}

// Icon types
export interface IconEntry {
  id: string;
  dataUrl: string;
  sourceUrl?: string;
  domain?: string;
  isCustom: boolean;
  createdAt: string;
}

// Background types
export type BackgroundType = 'none' | 'preset' | 'custom';

export interface BackgroundSettings {
  type: BackgroundType;
  presetId?: string;
  customDataUrl?: string;
  glassEffect: boolean;
  opacity: number;
}

export const PRESET_BACKGROUNDS: { id: string; name: string; css: string }[] = [
  { id: 'gradient-ocean', name: '海洋', css: 'linear-gradient(135deg, #0ea5e9 0%, #0891b2 50%, #0c4a6e 100%)' },
  { id: 'gradient-sunset', name: '日落', css: 'linear-gradient(135deg, #f97316 0%, #e11d48 50%, #701a75 100%)' },
  { id: 'gradient-forest', name: '森林', css: 'linear-gradient(135deg, #22c55e 0%, #166534 50%, #14532d 100%)' },
  { id: 'gradient-midnight', name: '午夜', css: 'linear-gradient(135deg, #6366f1 0%, #4338ca 50%, #1e1b4b 100%)' },
  { id: 'gradient-rose', name: '玫瑰', css: 'linear-gradient(135deg, #f43f5e 0%, #e11d48 50%, #be185d 100%)' },
  { id: 'gradient-neutral', name: '素灰', css: 'linear-gradient(135deg, #9ca3af 0%, #6b7280 50%, #374151 100%)' },
];
