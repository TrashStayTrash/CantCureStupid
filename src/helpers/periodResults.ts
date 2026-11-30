import type { DailyResult, PeriodResult, StatsPeriod } from "../types/chess";

type ResultTotals = Pick<PeriodResult, "wins" | "losses">;
interface PeriodSlot {
  key: string;
  label: string;
}

const DAY_KEY_LENGTH = 10;
const MONTH_KEY_LENGTH = 7;
const YEAR_KEY_LENGTH = 4;

const DAY_LABEL_FORMAT = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });
const MONTH_LABEL_FORMAT = new Intl.DateTimeFormat(undefined, { month: "short", year: "numeric" });

function twoDigits(value: number): string {
  return String(value).padStart(2, "0");
}

function dayKeyOf(date: Date): string {
  return `${date.getFullYear()}-${twoDigits(date.getMonth() + 1)}-${twoDigits(date.getDate())}`;
}

/** Local date of a `YYYY-MM-DD` key (never parsed as UTC, so the day never shifts). */
function dateOfKey(dayKey: string): Date {
  const [year, month, day] = dayKey.split("-").map(Number);
  return new Date(year, month - 1, day);
}

function mondayOfWeek(date: Date): Date {
  const daysSinceMonday = (date.getDay() + 6) % 7;
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() - daysSinceMonday);
}

function totalsByKey(dailyResults: DailyResult[], keyLength: number): Map<string, ResultTotals> {
  const totals = new Map<string, ResultTotals>();
  for (const dailyResult of dailyResults) {
    const key = dailyResult.date.slice(0, keyLength);
    const current = totals.get(key) ?? { wins: 0, losses: 0 };
    totals.set(key, { wins: current.wins + dailyResult.wins, losses: current.losses + dailyResult.losses });
  }
  return totals;
}

/** One result per slot; a slot without game stays at zero so the gaps remain visible. */
function resultsOfSlots(slots: PeriodSlot[], totals: Map<string, ResultTotals>): PeriodResult[] {
  return slots.map(({ key, label }) => ({ periodKey: key, periodLabel: label, wins: 0, losses: 0, ...totals.get(key) }));
}

function daySlots(firstDay: Date, dayCount: number): PeriodSlot[] {
  return Array.from({ length: dayCount }, (_, offset) => {
    const day = new Date(firstDay.getFullYear(), firstDay.getMonth(), firstDay.getDate() + offset);
    return { key: dayKeyOf(day), label: DAY_LABEL_FORMAT.format(day) };
  });
}

function monthSlots(firstMonth: Date, lastDay: Date): PeriodSlot[] {
  const slots: PeriodSlot[] = [];
  for (
    let month = firstMonth;
    month <= lastDay;
    month = new Date(month.getFullYear(), month.getMonth() + 1, 1)
  ) {
    slots.push({ key: dayKeyOf(month).slice(0, MONTH_KEY_LENGTH), label: MONTH_LABEL_FORMAT.format(month) });
  }
  return slots;
}

function yearSlots(firstYear: number, lastYear: number): PeriodSlot[] {
  return Array.from({ length: lastYear - firstYear + 1 }, (_, offset) => {
    const year = String(firstYear + offset);
    return { key: year, label: year };
  });
}

/**
 * Bars of the chart, from the wins and losses per day (oldest first).
 * - Week: the days of the current week, or every day of the current month when `showWholeMonth` is on.
 * - Month: every month from the first one with games up to the current one.
 * - Year: every year from the first one with games up to the current one.
 * Empty when there is no saved game at all.
 */
export function buildPeriodResults(
  dailyResults: DailyResult[],
  period: StatsPeriod,
  showWholeMonth: boolean,
  today: Date = new Date(),
): PeriodResult[] {
  if (dailyResults.length === 0) return [];
  const firstGameDay = dateOfKey(dailyResults[0].date);

  if (period === "Week" && showWholeMonth) {
    const dayCountOfMonth = new Date(today.getFullYear(), today.getMonth() + 1, 0).getDate();
    const firstDayOfMonth = new Date(today.getFullYear(), today.getMonth(), 1);
    return resultsOfSlots(daySlots(firstDayOfMonth, dayCountOfMonth), totalsByKey(dailyResults, DAY_KEY_LENGTH));
  }
  if (period === "Week") {
    return resultsOfSlots(daySlots(mondayOfWeek(today), 7), totalsByKey(dailyResults, DAY_KEY_LENGTH));
  }
  if (period === "Month") {
    const firstMonth = new Date(firstGameDay.getFullYear(), firstGameDay.getMonth(), 1);
    return resultsOfSlots(monthSlots(firstMonth, today), totalsByKey(dailyResults, MONTH_KEY_LENGTH));
  }
  return resultsOfSlots(
    yearSlots(firstGameDay.getFullYear(), today.getFullYear()),
    totalsByKey(dailyResults, YEAR_KEY_LENGTH),
  );
}
