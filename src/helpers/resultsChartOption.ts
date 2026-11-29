import type { EChartsOption } from "echarts";
import type { PeriodResult } from "../types/chess";

const WIN_COLOR = "#81b64c";
const LOSS_COLOR = "#e32d2d";
const AXIS_TEXT_COLOR = "#b8b8b8";
const GRID_LINE_COLOR = "rgba(255, 255, 255, 0.12)";

/** One stacked bar per period: losses at the bottom, wins on top (see design/mocks/mock_graph.png). */
export function resultsChartOption(results: PeriodResult[]): EChartsOption {
  return {
    backgroundColor: "transparent",
    animationDuration: 300,
    grid: { left: 40, right: 16, top: 16, bottom: 28 },
    tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
    xAxis: {
      type: "category",
      data: results.map((result) => result.periodLabel),
      axisLine: { lineStyle: { color: GRID_LINE_COLOR } },
      axisTick: { show: false },
      axisLabel: { color: AXIS_TEXT_COLOR, hideOverlap: true },
    },
    yAxis: {
      type: "value",
      minInterval: 1,
      axisLabel: { color: AXIS_TEXT_COLOR },
      splitLine: { lineStyle: { color: GRID_LINE_COLOR } },
    },
    series: [
      {
        name: "Losses",
        type: "bar",
        stack: "games",
        itemStyle: { color: LOSS_COLOR },
        barCategoryGap: "10%",
        data: results.map((result) => result.losses),
      },
      {
        name: "Wins",
        type: "bar",
        stack: "games",
        itemStyle: { color: WIN_COLOR },
        data: results.map((result) => result.wins),
      },
    ],
  };
}
