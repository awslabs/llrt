import { runSuite, runTestDynamic } from "../intl402.harness.js";

runSuite(import.meta.url, runTestDynamic, [
  "transition-at-instant-boundaries.js", // Jiff cannot represent the full Temporal date range.
]);
