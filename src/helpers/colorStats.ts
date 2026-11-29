import type { ColorStats, PieceStats } from "../types/chess";

/** Game type name of the entry that covers every game type. */
export const ALL_GAME_TYPES = "All";

const EMPTY_PIECE_STATS: PieceStats = { games: 0, wins: 0, accuracy: null };

/** Stats of both colors for a game type (or `All`); zeros while nothing is loaded. */
export function colorStatsOf(colorStatsList: ColorStats[], gameType: string): ColorStats {
  return (
    colorStatsList.find((colorStats) => colorStats.gameType === gameType) ?? {
      gameType,
      white: EMPTY_PIECE_STATS,
      black: EMPTY_PIECE_STATS,
    }
  );
}

/** Share of won games among the saved games of a color (draws are not saved); `null` without games. */
export function winPercentageOf(pieceStats: PieceStats): number | null {
  if (pieceStats.games === 0) return null;
  return Math.round((pieceStats.wins / pieceStats.games) * 100);
}
