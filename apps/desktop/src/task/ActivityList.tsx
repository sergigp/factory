import { useState } from "react";
import { fullTime, timeOfDay, useNow } from "../app/time";
import { actorOf, byDay, isFailed, itemText, type Actor, type ActivityItem, type FailedGroup, type HistoryItem, type SessionEntry } from "./activity";

const ACTOR_LABELS: Record<Actor, string> = {
  you: "You",
  agent: "Agent",
  factory: "Factory",
};

/** The items under their day headings, groups collapsed, notes cut behind "more";
 * `limit` keeps the newest that many. */
export function ActivityList({ items, limit, onOpenLog }: { items: readonly ActivityItem[]; limit?: number; onOpenLog(log: string): void }) {
  const now = useNow();
  return (
    <div className="activity">
      {byDay(items.slice(0, limit), now).map((day) => (
        <section key={day.heading} className="activity-day" aria-label={day.heading}>
          <h3 className="label">{day.heading}</h3>
          <ol className="activity-list">
            {day.items.map((item, index) => (
              <Row key={`${item.at}-${index}`} item={item} now={now} onOpenLog={onOpenLog} />
            ))}
          </ol>
        </section>
      ))}
    </div>
  );
}

/** One item: its time, who acted and what happened, with what it offers. */
function Row({ item, now, onOpenLog }: { item: ActivityItem; now: Date; onOpenLog(log: string): void }) {
  const actor = actorOf(item);
  const classes = ["activity-item", item.kind === "history" ? "activity-light" : "activity-agent", isFailed(item) ? "tone-danger" : ""];
  return (
    <li className={classes.filter((name) => name !== "").join(" ")}>
      <time className="when muted" dateTime={item.at} title={fullTime(item.at)}>
        {timeOfDay(item.at)}
      </time>
      <span className={`actor actor-${actor}`}>{ACTOR_LABELS[actor]}</span>
      <span className="grow">
        {item.kind === "history" && <HistoryText item={item} onOpenLog={onOpenLog} />}
        {item.kind === "session" && <SessionText item={item} now={now} onOpenLog={onOpenLog} />}
        {item.kind === "failed-group" && <GroupText group={item} now={now} onOpenLog={onOpenLog} />}
      </span>
    </li>
  );
}

/** A history item's sentence, cut until "more" shows it whole, with the log its note names. */
function HistoryText({ item, onOpenLog }: { item: HistoryItem; onOpenLog(log: string): void }) {
  const [whole, setWhole] = useState(false);
  const { full, log } = item;
  return (
    <>
      <span className="activity-text">{whole && full !== undefined ? full : item.sentence}</span>
      {full !== undefined && (
        <button type="button" className="link" onClick={() => setWhole(!whole)}>
          {whole ? "less" : "more"}
        </button>
      )}
      {log !== undefined && <OpenLog log={log} onOpenLog={onOpenLog} />}
    </>
  );
}

function SessionText({ item, now, onOpenLog }: { item: SessionEntry; now: Date; onOpenLog(log: string): void }) {
  return (
    <>
      <span className="activity-text">{itemText(item, now)}</span>
      <OpenLog log={item.session.log} onOpenLog={onOpenLog} />
    </>
  );
}

/** A group of failed attempts, collapsed until asked, then each attempt as its own entry. */
function GroupText({ group, now, onOpenLog }: { group: FailedGroup; now: Date; onOpenLog(log: string): void }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <span className="activity-text">{itemText(group, now)}</span>
      <button type="button" className="link" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? "Hide attempts" : "Show attempts"}
      </button>
      {open && (
        <ol className="activity-list activity-attempts" aria-label="Attempts">
          {group.sessions.map((session) => (
            <Row key={session.session.log} item={session} now={now} onOpenLog={onOpenLog} />
          ))}
        </ol>
      )}
    </>
  );
}

function OpenLog({ log, onOpenLog }: { log: string; onOpenLog(log: string): void }) {
  return (
    <button type="button" className="link" onClick={() => onOpenLog(log)}>
      Open log
    </button>
  );
}
