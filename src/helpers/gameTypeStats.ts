import type { GameTypeStats, PlayerSummary, WinRate } from "../types/chess";

const EMPTY_WIN_RATE: WinRate = { winPercentage: null, lossPercentage: null, drawPercentage: null };
const EMPTY_SUMMARY: PlayerSummary = { totalGames: null, preferredGameType: null, bestRanking: null };

function toPercentage(gameCount: number, totalGames: number): number {
  return Math.round((gameCount / totalGames) * 100);
}

/** Win / loss / draw percentages of one game type; empty when no game was played. */
export function winRateOf(stats: GameTypeStats | null): WinRate {
  if (!stats || stats.totalGames === 0) return EMPTY_WIN_RATE;
  return {
    winPercentage: toPercentage(stats.wins, stats.totalGames),
    lossPercentage: toPercentage(stats.losses, stats.totalGames),
    drawPercentage: toPercentage(stats.draws, stats.totalGames),
  };
}

/** Win / loss / draw percentages summed over every game type. */
export function overallWinRate(statsList: GameTypeStats[]): WinRate {
  const sumOf = (pick: (stats: GameTypeStats) => number) =>
    statsList.reduce((sum, stats) => sum + pick(stats), 0);
  return winRateOf({
    gameType: "Rapid",
    totalGames: sumOf((stats) => stats.totalGames),
    wins: sumOf((stats) => stats.wins),
    losses: sumOf((stats) => stats.losses),
    draws: sumOf((stats) => stats.draws),
    bestRating: null,
    worstRating: null,
    currentRating: null,
    whiteWins: null,
    blackWins: null,
  });
}

/** Total games, preferred game type (most games played) and its best rating. */
export function summaryOf(statsList: GameTypeStats[]): PlayerSummary {
  if (statsList.length === 0) return EMPTY_SUMMARY;
  const totalGames = statsList.reduce((sum, stats) => sum + stats.totalGames, 0);
  const preferredStats = statsList.reduce((preferred, stats) =>
    stats.totalGames > preferred.totalGames ? stats : preferred,
  );
  if (preferredStats.totalGames === 0) return { ...EMPTY_SUMMARY, totalGames };
  return {
    totalGames,
    preferredGameType: preferredStats.gameType,
    bestRanking: preferredStats.bestRating,
  };
}
