// Convert Sun-Panel JSON export format to SS Panel format
// Sun-Panel schema: { version, appName, icons: IconGroup[], ... }
// IconGroup = { title, sort, children: Icon[] }
// Icon = { title, sort, icon: ItemIcon|null, url, lanUrl, description, openMethod }
// ItemIcon = { itemType, src?, text?, backgroundColor? }

interface SunPanelIcon {
  title: string
  sort: number
  icon: { itemType: number; src?: string; text?: string; backgroundColor?: string } | null
  url: string
  lanUrl: string
  description: string
  openMethod: number
}

interface SunPanelGroup {
  title: string
  sort: number
  children: SunPanelIcon[]
}

interface SunPanelJson {
  version: number
  appName: string
  exportTime: string
  appVersion: string
  icons?: SunPanelGroup[]
  md5: string
}

function extractIcon(item: SunPanelIcon): string | undefined {
  const icon = item.icon
  if (!icon) return undefined
  if (icon.src && (icon.src.startsWith('http') || icon.src.startsWith('data:'))) {
    return icon.src
  }
  return undefined
}

function bestUrl(item: SunPanelIcon): string {
  if (item.url && item.url.trim()) return item.url.trim()
  if (item.lanUrl && item.lanUrl.trim()) return item.lanUrl.trim()
  return ''
}

export function convertSunPanelToSSPanel(json: SunPanelJson) {
  if (json.appName !== 'Sun-Panel-Config') {
    throw new Error('不是有效的 Sun-Panel 配置文件')
  }

  const groups: SunPanelGroup[] = json.icons || []

  const categories: { id: string; name: string; sortOrder: number; tileColumns?: number }[] = []
  const items: {
    title: string
    url: string
    icon?: string
    description?: string
    categoryId?: string
    sortOrder: number
  }[] = []

  for (const group of groups) {
    const catId = crypto.randomUUID()
    categories.push({
      id: catId,
      name: group.title || '未命名分类',
      sortOrder: group.sort ?? 0,
    })

    for (let i = 0; i < group.children.length; i++) {
      const child = group.children[i]
      const url = bestUrl(child)
      if (!child.title.trim() || !url) continue

      items.push({
        title: child.title.trim(),
        url,
        icon: extractIcon(child),
        description: child.description || undefined,
        categoryId: catId,
        sortOrder: child.sort ?? i,
      })
    }
  }

  return { categories, items }
}
