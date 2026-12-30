import { spawn } from "node:child_process";
import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import process from "node:process";

const runTestFile = async (source: string) => {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), "llrt-test-runner-"));
  try {
    await fs.writeFile(path.join(dir, "sample.test.js"), source);
    // The runner resolves test files relative to its working directory
    const proc = spawn(path.resolve(process.argv0), ["test", "-d", "."], {
      cwd: dir,
    });
    return await new Promise((resolve, reject) => {
      proc.on("error", reject);
      proc.on("exit", resolve);
    });
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
};

describe("test runner", () => {
  it("should exit with 0 when all tests pass", async () => {
    expect(await runTestFile(`it("passes", () => {})`)).toEqual(0);
  });

  it("should exit with 1 when a test fails", async () => {
    expect(
      await runTestFile(`it("fails", () => { throw new Error("fail") })`)
    ).toEqual(1);
  });
});
