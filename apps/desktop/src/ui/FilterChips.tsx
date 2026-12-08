export interface Chip<T> {
  readonly name: string;
  readonly value: T;
  readonly count?: number;
}

/** A group of neutral chips, exactly one pressed. */
export function FilterChips<T>({ label, chips, selected, onSelect }: { label: string; chips: readonly Chip<T>[]; selected: T; onSelect: (value: T) => void }) {
  return (
    <div className="filters" role="group" aria-label={label}>
      {chips.map((chip) => (
        <button key={chip.name} type="button" className="filter" aria-pressed={selected === chip.value} onClick={() => onSelect(chip.value)}>
          {chip.name}
          {chip.count !== undefined && ` ${chip.count}`}
        </button>
      ))}
    </div>
  );
}
