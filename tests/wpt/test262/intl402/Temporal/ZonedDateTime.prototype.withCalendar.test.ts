import { runSuite, runTestDynamic } from "../intl402.harness.js";

runSuite(import.meta.url, runTestDynamic, [
  "extreme-dates.js", // Jiff cannot represent the full Temporal date range.
]);
