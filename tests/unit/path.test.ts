import defaultImport from "node:path";
import legacyImport from "path";

import path from "node:path";
import { platform } from "node:os";
const IS_WINDOWS = platform() === "win32";

it("node:path should be the same as path", () => {
  expect(defaultImport).toStrictEqual(legacyImport);
});

const {
  basename,
  dirname,
  extname,
  format,
  parse,
  join,
  resolve,
  normalize,
  isAbsolute,
  relative,
} = defaultImport;

const normalizeSeparator = (string: string) => {
  return string.replaceAll("\\", path.sep).replaceAll("/", path.sep);
};

//relative depends on cwd if any argument is relative
const calculateRelativeDepth = (from: string, to: string) => {
  const fromParts = path.resolve(from).split(path.sep);
  const toParts = path.resolve(to).split(path.sep);

  //find the first index where the paths differ
  let i = 0;
  while (
    i < fromParts.length &&
    i < toParts.length &&
    fromParts[i] === toParts[i]
  ) {
    i++;
  }

  //calculate how many '../' are needed from "from" to reach common base directory
  const upLevels = fromParts.length - i;
  const downPath = toParts.slice(i).join(path.sep);

  //return the correct number of '../' segments followed by the remaining "to" path
  return `${`..${path.sep}`.repeat(upLevels)}${downPath}`;
};

describe("basename", () => {
  it("should return the last portion of a path", () => {
    expect(basename("C:/foo/bar/baz.txt")).toEqual("baz.txt");
    expect(basename("/foo/bar/baz.txt")).toEqual("baz.txt");
    expect(basename("/foo/bar/baz.txt", ".txt")).toEqual("baz");
    expect(basename("/foo/bar/baz/")).toEqual("baz");
    expect(basename("/foo/bar/baz")).toEqual("baz");
    expect(basename("baz.txt")).toEqual("baz.txt");
    expect(basename("/foo/bar/")).toEqual("bar");
    expect(basename("/foo/bar")).toEqual("bar");
    expect(basename("/foo/")).toEqual("foo");
    expect(basename("/foo")).toEqual("foo");
    expect(basename("/")).toEqual("");
    expect(basename("")).toEqual("");
  });

  it("should ignore every trailing separator", () => {
    expect(basename("/foo/bar//")).toEqual("bar");
    expect(basename("foo///")).toEqual("foo");
  });

  it("should only remove the suffix from the end of the name", () => {
    expect(basename("/tmp/app.js.map", ".js")).toEqual("app.js.map");
    expect(basename("/tmp/file.txt", "file")).toEqual("file.txt");
    expect(basename("/tmp/file.txt", "e.txt")).toEqual("fil");
    expect(basename("/tmp/a.txt/", ".txt")).toEqual("a");
    expect(basename("/tmp/.txt", ".txt")).toEqual(".txt");
    expect(basename("aaa", "aaa")).toEqual("");
  });
});

describe("dirname", () => {
  it("should return the directory path of a given path", () => {
    // dirname preserves the separator style from the input
    expect(dirname("/foo/bar/baz.txt")).toEqual("/foo/bar");
    expect(dirname("/foo/bar/baz/")).toEqual("/foo/bar");
    expect(dirname("/foo/bar/baz")).toEqual("/foo/bar");
    expect(dirname("/foo/bar/")).toEqual("/foo");
    expect(dirname("/foo/bar")).toEqual("/foo");
    expect(dirname("/foo/")).toEqual("/");
    expect(dirname("/foo")).toEqual("/");
    expect(dirname("/")).toEqual("/");
    expect(dirname("baz.txt")).toEqual(".");
    expect(dirname("")).toEqual(".");
    if (IS_WINDOWS) {
      expect(dirname("C:\\foo\\bar\\baz.txt")).toEqual("C:\\foo\\bar");
      expect(dirname("C:\\foo\\bar")).toEqual("C:\\foo");
      expect(dirname("C:\\foo")).toEqual("C:\\");
      expect(dirname("C:\\")).toEqual("C:\\");
    }
  });
});

describe("extname", () => {
  it("should return the extension of a given path", () => {
    expect(extname("/foo/bar/baz.txt")).toEqual(".txt");
    expect(extname("/foo/bar/baz.tar.gz")).toEqual(".gz");
    expect(extname("/foo/bar/baz.")).toEqual(".");
    expect(extname("/foo/bar/baz")).toEqual("");
    expect(extname("baz.txt")).toEqual(".txt");
    expect(extname("baz.tar.gz")).toEqual(".gz");
    expect(extname("baz.")).toEqual(".");
    expect(extname("baz")).toEqual("");
    expect(extname(".baz")).toEqual("");
    expect(extname("")).toEqual("");
  });

  it("should find the extension of a name that starts with a dot", () => {
    expect(extname(".eslintrc.json")).toEqual(".json");
    expect(extname("/home/user/.config.js")).toEqual(".js");
    expect(extname("..txt")).toEqual(".txt");
    expect(extname("...")).toEqual(".");
    expect(extname("..")).toEqual("");
    expect(extname(".")).toEqual("");
  });

  it("should ignore every trailing separator", () => {
    expect(extname("/foo/bar.txt//")).toEqual(".txt");
  });
});

describe("format", () => {
  it("should return a path string from an object", () => {
    const pathObj1 = {
      root: path.sep,
      dir: normalizeSeparator("/foo/bar"),
      base: "baz.txt",
      ext: ".txt",
      name: "baz",
    };
    const pathObj2 = {
      dir: normalizeSeparator("/foo/bar"),
      base: "baz.txt",
    };
    const pathObj3 = {
      root: path.sep,
      base: "baz.txt",
    };
    const pathObj4 = {
      name: "baz",
    };
    expect(format(pathObj1)).toEqual(normalizeSeparator("/foo/bar/baz.txt"));
    expect(format(pathObj2)).toEqual(normalizeSeparator("/foo/bar/baz.txt"));
    expect(format(pathObj3)).toEqual(normalizeSeparator("/baz.txt"));
    expect(format(pathObj4)).toEqual(normalizeSeparator("baz"));
  });
});

describe("parse", () => {
  it("should return an object from a path string", () => {
    const pathStr1 = normalizeSeparator("/foo/bar/baz.txt");
    const pathStr2 = normalizeSeparator("/foo/bar/baz/");
    const pathStr3 = normalizeSeparator("baz.txt");
    const pathStr4 = normalizeSeparator("/foo/bar/baz.tar.gz");

    const pathObj1 = {
      root: path.sep,
      dir: normalizeSeparator("/foo/bar"),
      base: "baz.txt",
      ext: ".txt",
      name: "baz",
    };
    const pathObj2 = {
      root: path.sep,
      dir: normalizeSeparator("/foo/bar"),
      base: "baz",
      ext: "",
      name: "baz",
    };
    const pathObj3 = {
      root: "",
      dir: "",
      base: "baz.txt",
      ext: ".txt",
      name: "baz",
    };
    const pathObj4 = {
      root: path.sep,
      dir: normalizeSeparator("/foo/bar"),
      base: "baz.tar.gz",
      ext: ".gz",
      name: "baz.tar",
    };
    expect(parse(pathStr1)).toStrictEqual(pathObj1);
    expect(parse(pathStr2)).toStrictEqual(pathObj2);
    expect(parse(pathStr3)).toStrictEqual(pathObj3);
    expect(parse(pathStr4)).toStrictEqual(pathObj4);
  });

  it("should split a name that starts with a dot", () => {
    expect(
      parse(normalizeSeparator("/home/user/.eslintrc.json"))
    ).toStrictEqual({
      root: path.sep,
      dir: normalizeSeparator("/home/user"),
      base: ".eslintrc.json",
      ext: ".json",
      name: ".eslintrc",
    });
  });

  it("should keep a trailing dot segment as the base", () => {
    const dot = { root: "", dir: "", base: ".", ext: "", name: "." };
    const dotDot = { root: "", dir: "", base: "..", ext: "", name: ".." };

    expect(parse(".")).toStrictEqual(dot);
    expect(parse("..")).toStrictEqual(dotDot);
    expect(parse(normalizeSeparator("foo/bar/."))).toStrictEqual({
      ...dot,
      dir: normalizeSeparator("foo/bar"),
    });
    expect(parse(normalizeSeparator("foo/bar/.."))).toStrictEqual({
      ...dotDot,
      dir: normalizeSeparator("foo/bar"),
    });
  });

  it("should use the root as its own dir", () => {
    expect(parse(path.sep)).toStrictEqual({
      root: path.sep,
      dir: path.sep,
      base: "",
      ext: "",
      name: "",
    });
  });
});

describe("join", () => {
  it("should concatenate path segments and normalize the resulting path", () => {
    expect(join("/foo", "bar", "baz/asdf", "quux", "..")).toEqual(
      normalizeSeparator("/foo/bar/baz/asdf")
    );
    expect(join("/foo", "bar", "baz", "/asdf", "quux")).toEqual(
      normalizeSeparator("/foo/bar/baz/asdf/quux")
    );
    expect(join("/", "foo", "bar", "baz", "../asdf", "quux")).toEqual(
      normalizeSeparator("/foo/bar/asdf/quux")
    );
  });

  it("should keep leading parent segments of relative paths", () => {
    expect(join("..", "foo")).toEqual(normalizeSeparator("../foo"));
    expect(join("foo", "..", "..", "bar")).toEqual(
      normalizeSeparator("../bar")
    );
  });

  it("should treat a later segment starting with a separator as relative to the first", () => {
    expect(join("foo", "/bar")).toEqual(normalizeSeparator("foo/bar"));
    expect(join(".", "/bar")).toEqual("bar");
  });

  it("should return . when nothing is left", () => {
    expect(join("foo", "..")).toEqual(".");
    expect(join("")).toEqual(".");
  });
});

describe("resolve", () => {
  it("should resolve a sequence of paths and return an absolute path", () => {
    // On Windows, paths starting with "/" are relative to the current drive
    // So resolve("/foo/bar") returns "D:\foo\bar" if current drive is D:
    const drivePrefix = IS_WINDOWS ? process.cwd().slice(0, 2) : "";

    expect(resolve("/foo/bar", "./baz")).toEqual(
      drivePrefix + normalizeSeparator("/foo/bar/baz")
    );
    expect(resolve("/foo/bar", "/tmp/file/")).toEqual(
      drivePrefix + normalizeSeparator("/tmp/file")
    );

    expect(resolve("wwwroot", "static_files/png/", "../gif/image.gif")).toEqual(
      join(process.cwd(), "wwwroot", "static_files", "gif", "image.gif")
    );
  });
});

describe("normalize", () => {
  it("should normalize a path string", () => {
    expect(normalize("/foo/bar//baz/asdf/quux/..")).toEqual(
      normalizeSeparator("/foo/bar/baz/asdf")
    );
    expect(normalize("foo/bar//baz/asdf/quux/..")).toEqual(
      normalizeSeparator("foo/bar/baz/asdf")
    );
    expect(normalize("foo/bar/../baz/asdf")).toEqual(
      normalizeSeparator("foo/baz/asdf")
    );
    expect(normalize("../foo/../../bar")).toEqual(
      normalizeSeparator("../../bar")
    );
    expect(normalize("")).toEqual(".");
  });
});

describe("isAbsolute", () => {
  it("should determine if a path is absolute", () => {
    if (IS_WINDOWS) {
      expect(isAbsolute("C:\\foo\\bar\\baz")).toEqual(true);
      expect(isAbsolute("\\\\server\\share")).toEqual(true); // UNC path
      expect(isAbsolute("\\foo\\bar\\baz")).toEqual(true); // Root-relative path is absolute on Windows
      expect(isAbsolute("foo\\bar\\baz")).toEqual(false);
      expect(isAbsolute("C:\\")).toEqual(true);
      expect(isAbsolute(".")).toEqual(false);
    } else {
      expect(isAbsolute("/foo/bar/baz")).toEqual(true);
      expect(isAbsolute("////foo/bar/baz")).toEqual(true);
      expect(isAbsolute("foo/bar/baz")).toEqual(false);
      expect(isAbsolute("/")).toEqual(true);
      expect(isAbsolute(".")).toEqual(false);
    }
  });
});

describe("relative", () => {
  it("should return the relative path between two absolute directories", () => {
    const from = normalizeSeparator("/Users/test/dir1");
    const to = normalizeSeparator("/Users/test/dir2");
    const result = relative(from, to);
    expect(result).toBe(normalizeSeparator("../dir2"));
  });

  it("should return the relative path between nested absolute directories", () => {
    const from = normalizeSeparator("dir1/subdir1");
    const to = normalizeSeparator("dir2/subdir2");
    const result = relative(from, to);
    expect(result).toBe(normalizeSeparator("../../dir2/subdir2"));
  });

  it("should return '.' for the same absolute directory", () => {
    const from = normalizeSeparator("/Users/test/dir1");
    const to = normalizeSeparator("/Users/test/dir1");
    const result = relative(from, to);
    expect(result).toBe("");
  });

  it("should return the relative path between two non-absolute directories", () => {
    const from = normalizeSeparator("dir1/subdir1");
    const to = normalizeSeparator("dir2/subdir2");
    const result = relative(from, to);
    expect(result).toBe(normalizeSeparator("../../dir2/subdir2"));
  });

  it("should return the relative path with one non-absolute directory", () => {
    if (IS_WINDOWS) {
      const from = "dir1\\subdir1";
      const to = "C:\\Users\\test\\dir2\\subdir2";
      const expected = calculateRelativeDepth(from, to);
      const result = relative(from, to);
      expect(result).toBe(expected);
    } else {
      const from = "dir1/subdir1";
      const to = "/Users/test/dir2/subdir2";
      const expected = calculateRelativeDepth(from, to);
      const result = relative(from, to);
      expect(result).toBe(expected);
    }
  });

  it('should return the relative path when "to" is a non-absolute file', () => {
    const from = normalizeSeparator("dir1");
    const to = normalizeSeparator("dir2/file.txt");

    const expected = calculateRelativeDepth(from, to);
    const result = relative(from, to);

    expect(result).toBe(expected);
  });

  it('should return the relative path when "from" is a non-absolute file', () => {
    const from = normalizeSeparator("dir1/file.txt");
    const to = normalizeSeparator("dir2");

    const expected = calculateRelativeDepth(from, to);
    const result = relative(from, to);

    expect(result).toBe(expected);
  });

  it('should return the relative path when both "from" and "to" are non-absolute files', () => {
    const from = normalizeSeparator("dir1/file1.txt");
    const to = normalizeSeparator("dir2/file2.txt");

    const expected = calculateRelativeDepth(from, to);
    const result = relative(from, to);

    expect(result).toBe(expected);
  });

  it("should return the relative path between non-absolute and absolute paths", () => {
    if (IS_WINDOWS) {
      const from = "dir1";
      const to = "C:\\Users\\test\\dir2\\file.txt";
      const expected = calculateRelativeDepth(from, to);
      const result = relative(from, to);
      expect(result).toBe(expected);
    } else {
      const from = "dir1";
      const to = "/Users/test/dir2/file.txt";
      const expected = calculateRelativeDepth(from, to);
      const result = relative(from, to);
      expect(result).toBe(expected);
    }
  });
});
