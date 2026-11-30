import type { GameType, PreferredOpening, StatsPeriod } from "../types/chess";

export const GAME_TYPES: GameType[] = ["Rapid", "Blitz", "Delayed", "Challenge"];
export const OPENING_TAB = "Opening";
export const STATS_PERIODS: StatsPeriod[] = ["Week", "Month", "Year"];

const EMPTY_VALUE_TEXT = "—";

export function formatPercentage(percentage: number | null): string {
  return percentage === null ? EMPTY_VALUE_TEXT : `${percentage}%`;
}

/** Accuracy with two decimals, so close averages of both colors stay distinguishable. */
export function formatAccuracy(accuracy: number | null): string {
  return accuracy === null ? EMPTY_VALUE_TEXT : `${accuracy.toFixed(2)}%`;
}

export function formatNumber(value: number | null): string {
  return value === null ? EMPTY_VALUE_TEXT : String(value);
}

/** Opening with its game count, e.g. `Vienna Game (123)` (slug `Vienna-Game`). */
export function formatOpeningWithCount(opening: PreferredOpening | null): string {
  return opening === null ? EMPTY_VALUE_TEXT : `${opening.slug.replace(/-/g, " ")} (${opening.games})`;
}

/** Readable opening name from its slug, e.g. `Vienna-Game` becomes `Vienna Game`. */
export function openingNameOf(slug: string): string {
  return slug.replace(/-/g, " ");
}

export function formatText(value: string | null): string {
  return value ?? EMPTY_VALUE_TEXT;
}
