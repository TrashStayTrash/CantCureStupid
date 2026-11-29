import { use } from "echarts/core";
import { BarChart } from "echarts/charts";
import { GridComponent, TooltipComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";

/** Registers only the ECharts parts the app uses (keeps the bundle small). Import once before using `<v-chart>`. */
use([BarChart, GridComponent, TooltipComponent, CanvasRenderer]);
