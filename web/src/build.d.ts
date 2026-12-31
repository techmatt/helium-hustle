// Constants vite.config.ts `define`s at build time (407).

/** The build stamp: local date and time, and the short commit (`+dirty` with uncommitted
 * changes). The Menu's About shows it. */
declare const __HH_BUILD__: string;
/** The deploy build (GitHub Pages): no play log or library server behind the page. */
declare const __HH_STATIC__: boolean;
