import type { Category, NavItem } from '@/core/types';

export interface ChromeBookmarkNode {
  id: string;
  title: string;
  url?: string;
  children?: ChromeBookmarkNode[];
}

export interface ChromeBookmarkImportPlanItem {
  title: string;
  url: string;
  categoryName?: string;
  sortOrder: number;
}

export interface ChromeBookmarkImportPlan {
  categoriesToCreate: Array<Omit<Category, 'id'>>;
  itemsToCreate: ChromeBookmarkImportPlanItem[];
  skippedDuplicates: number;
}

interface ImportContext {
  categories: Category[];
  items: NavItem[];
}

function normalizeUrl(url: string): string {
  try {
    const parsed = new URL(url.trim());
    parsed.hash = '';
    if (parsed.pathname === '/') {
      parsed.pathname = '';
    }
    return parsed.toString().replace(/\/$/, '').toLowerCase();
  } catch {
    return url.trim().replace(/\/$/, '').toLowerCase();
  }
}

function normalizeCategoryName(name: string): string {
  return name.trim().toLowerCase();
}

export function planChromeBookmarkImport(
  roots: ChromeBookmarkNode[],
  context: ImportContext,
): ChromeBookmarkImportPlan {
  const existingUrls = new Set(context.items.map((item) => normalizeUrl(item.url)));
  const existingCategories = new Set(context.categories.map((category) => normalizeCategoryName(category.name)));
  const newCategoryNames = new Set<string>();
  const categoryDisplayNames = new Map<string, string>();
  const itemsToCreate: ChromeBookmarkImportPlanItem[] = [];
  let skippedDuplicates = 0;

  function visit(node: ChromeBookmarkNode, folderName?: string) {
    if (node.url) {
      const normalized = normalizeUrl(node.url);
      if (existingUrls.has(normalized)) {
        skippedDuplicates += 1;
        return;
      }
      existingUrls.add(normalized);
      itemsToCreate.push({
        title: node.title.trim() || node.url,
        url: node.url,
        categoryName: folderName,
        sortOrder: context.items.length + itemsToCreate.length,
      });
      if (folderName) {
        const key = normalizeCategoryName(folderName);
        if (!existingCategories.has(key)) {
          newCategoryNames.add(key);
          categoryDisplayNames.set(key, folderName);
        }
      }
      return;
    }

    const nextFolder = node.title.trim() || folderName;
    for (const child of node.children ?? []) {
      visit(child, nextFolder);
    }
  }

  for (const root of roots) {
    visit(root);
  }

  const categoriesToCreate = [...newCategoryNames].map((key, index) => ({
    name: categoryDisplayNames.get(key) ?? key,
    sortOrder: context.categories.length + index,
  }));

  return {
    categoriesToCreate,
    itemsToCreate,
    skippedDuplicates,
  };
}
