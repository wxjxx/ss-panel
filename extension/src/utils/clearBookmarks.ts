export async function clearBookmarkItems<T extends { id: string }>(
  items: readonly T[],
  deleteItem: (id: string) => Promise<void>,
): Promise<number> {
  const ids = items.map((item) => item.id);
  for (const id of ids) {
    await deleteItem(id);
  }
  return ids.length;
}
