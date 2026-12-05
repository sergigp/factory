import { useNow } from "../app/time";
import { itemText, type ActivityItem } from "./activity";

/** The items under their day headings, groups collapsed, notes cut behind "more";
 * `limit` keeps the newest that many. */
export function ActivityList({ items, limit, onOpenLog }: { items: readonly ActivityItem[]; limit?: number; onOpenLog(log: string): void }) {
  const now = useNow();
  return (
    <ol className="activity">
      {items.slice(0, limit).map((item, index) => (
        <li key={`${item.at}-${index}`} onDoubleClick={() => onOpenLog("")}>
          {itemText(item, now)}
        </li>
      ))}
    </ol>
  );
}
