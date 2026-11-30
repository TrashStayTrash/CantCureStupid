/** Share of games by outcome, in percent. `null` while no data is available. */
export interface WinRate {
  winPercentage: number | null;
  lossPercentage: number | null;
  drawPercentage: number | null;
}

export interface PlayerSummary {
  totalGames: number | null;
  preferredGameType: string | null;
  bestRanking: number | null;
}

/** Mirrors `PreferredOpening` in src-tauri/src/sync/preferred_opening.rs. */
export interface PreferredOpening {
  slug: string;
  games: number;
}

/** Mirrors `OpeningCount` in src-tauri/src/stats/opening_counts.rs. */
export interface OpeningCount {
  slug: string;
  games: number;
  wins: number;
  losses: number;
}

/** Mirrors `GameTypeStats` in src-tauri/src/parsers/player_stats.rs. */
export interface GameTypeStats {
  gameType: GameType;
  totalGames: number;
  wins: number;
  losses: number;
  draws: number;
  bestRating: number | null;
  worstRating: number | null;
  currentRating: number | null;
  whiteWins: number | null;
  blackWins: number | null;
}

/** Mirrors `PieceStats` in src-tauri/src/sync/color_stats.rs: games saved with one color. */
export interface PieceStats {
  games: number;
  wins: number;
  /** Average Chess.com accuracy of the analysed games; `null` when none was analysed. */
  accuracy: number | null;
}

/** Mirrors `ColorStats` in src-tauri/src/sync/color_stats.rs. `gameType` is a game type or `All`. */
export interface ColorStats {
  gameType: string;
  white: PieceStats;
  black: PieceStats;
}

/** Wins and losses of one day (or week/month depending on the selected period). */
export interface PeriodResult {
  /** Day (`YYYY-MM-DD`), month (`YYYY-MM`) or year (`YYYY`) of the bar: what the games of the bar are found with. */
  periodKey: string;
  periodLabel: string;
  wins: number;
  losses: number;
}

/** Tab of the game type card: a game type, or the openings grid. */
export type StatsTab = GameType | "Opening";

export type GameType = "Rapid" | "Blitz" | "Delayed" | "Challenge";
export type StatsPeriod = "Week" | "Month" | "Year";

/** Mirrors `DailyResult` in src-tauri/src/sync/daily_results.rs: wins and losses of one day (`YYYY-MM-DD`). */
export interface DailyResult {
  date: string;
  wins: number;
  losses: number;
}

/** Mirrors `PeriodGame` in src-tauri/src/stats/period_games.rs: one saved game of a chart bar. */
export interface PeriodGame {
  date: string;
  white: boolean;
  win: boolean;
  openingSlug: string | null;
}
