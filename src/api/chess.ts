import { invoke } from "@tauri-apps/api/core";
import type { ColorStats, DailyResult, GameTypeStats, OpeningCount, PeriodGame, PreferredOpening } from "../types/chess";

/** Stats of every game type (Rapid, Blitz, Delayed, Challenge) of a Chess.com player. */
export function fetchPlayerStats(username: string): Promise<GameTypeStats[]> {
  return invoke("fetch_player_stats", { username });
}

/**
 * Fetches the new games of the saved user from Chess.com into the local tables; resolves the number of new games.
 * With `fullHistory`, every month since the subscription is fetched again to refresh the accuracy of saved games.
 */
export function syncPlayerGames(fullHistory = false): Promise<number> {
  return invoke("sync_player_games", { fullHistory });
}

/** Fetches again every month from the oldest to the newest game saved without opening and sets it; resolves the number of games updated. */
export function refreshUndefinedOpenings(): Promise<number> {
  return invoke("refresh_undefined_openings");
}

/** Games, wins and accuracy by color of every game type and of all of them (`All`), read from the local tables. */
export function fetchColorStats(): Promise<ColorStats[]> {
  return invoke("fetch_color_stats");
}

/** The opening used in the most saved games and its game count, or null while none is known. */
export function fetchPreferredOpening(): Promise<PreferredOpening | null> {
  return invoke("fetch_preferred_opening");
}

/** Wins and losses per day of a game type (or `All`), read from the local tables, oldest day first. */
export function fetchDailyResults(gameType: string): Promise<DailyResult[]> {
  return invoke("fetch_daily_results", { gameType });
}

/** Every known opening with the number of saved games that used it, read from the local tables. */
export function fetchOpeningCounts(): Promise<OpeningCount[]> {
  return invoke("fetch_opening_counts");
}

/** Games of a game type (or `All`) played during a day, month or year (`YYYY-MM-DD`, `YYYY-MM`, `YYYY`), oldest first. */
export function fetchPeriodGames(gameType: string, periodKey: string): Promise<PeriodGame[]> {
  return invoke("fetch_period_games", { gameType, periodKey });
}
