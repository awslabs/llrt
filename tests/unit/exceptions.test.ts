describe("globalThis", () => {
  it("globalThis should have a DOMException", () => {
    expect(new globalThis.DOMException()).toBeDefined();
  });
  it("globalThis.DOMException() should have a message", () => {
    expect(new globalThis.DOMException().message).toBeDefined();
  });
  it("globalThis.DOMException() should have a name", () => {
    expect(new globalThis.DOMException().name).toBeDefined();
  });
  it("globalThis.DOMException() should have a stack", () => {
    expect(new globalThis.DOMException().stack).toBeDefined();
  });
  it("globalThis.DOMException() should have a toString()", () => {
    expect(new globalThis.DOMException().toString()).toBeDefined();
  });
});

describe("DOMException()", () => {
  const e = new DOMException();

  it("should have a message", () => {
    expect(e.message).toBeDefined();
  });
  it("message should be the initial value", () => {
    expect(e.message).toEqual("");
  });
  it("should have a name", () => {
    expect(e.name).toBeDefined();
  });
  it("name should be the initial value", () => {
    expect(e.name).toEqual("Error");
  });
  it("should have a stack", () => {
    expect(e.stack).toBeDefined();
  });
  it("should have a toString()", () => {
    expect(e.toString()).toBeDefined();
  });
  it("toString() should return the string 'Error'", () => {
    expect(e.toString()).toEqual("Error");
  });
  it("message should be the same for thrown and caught exceptions", () => {
    try {
      throw new DOMException();
    } catch (ex) {
      expect(ex.message).toEqual("");
    }
  });
  it("name should be the same for thrown and caught exceptions", () => {
    try {
      throw new DOMException();
    } catch (ex) {
      expect(ex.name).toEqual("Error");
    }
  });
});

describe("DOMException('abc')", () => {
  const e = new DOMException("abc");

  it("message should be the string 'abc'", () => {
    expect(e.message).toEqual("abc");
  });
  it("name should be the initial value", () => {
    expect(e.name).toEqual("Error");
  });
  it("toString() should return the string 'Error: abc'", () => {
    expect(e.toString()).toEqual("Error: abc");
  });
  it("message should be the same for thrown and caught exceptions", () => {
    try {
      throw new DOMException("abc");
    } catch (ex) {
      expect(ex.message).toEqual("abc");
    }
  });
  it("name should be the same for thrown and caught exceptions", () => {
    try {
      throw new DOMException("abc");
    } catch (ex) {
      expect(ex.name).toEqual("Error");
    }
  });
});

describe("DOMException('abc', 'def')", () => {
  const e = new DOMException("abc", "def");

  it("message should be the string 'abc'", () => {
    expect(e.message).toEqual("abc");
  });
  it("name should be the string 'def'", () => {
    expect(e.name).toEqual("def");
  });
  it("toString() should return the string 'def: abc'", () => {
    expect(e.toString()).toEqual("def: abc");
  });
  it("message should be the same for thrown and caught exceptions", () => {
    try {
      throw new DOMException("abc", "def");
    } catch (ex) {
      expect(ex.message).toEqual("abc");
    }
  });
  it("name should be the same for thrown and caught exceptions", () => {
    try {
      throw new DOMException("abc", "def");
    } catch (ex) {
      expect(ex.name).toEqual("def");
    }
  });
});

describe("Error.prototype.stack", () => {
  // Methods, because the bundler can rename plain functions
  const thrower = {
    throwError() {
      throw new Error("abc");
    },
    throwNative() {
      (null as any).x;
    },
    throwSubclass() {
      class CustomError extends Error {}
      throw new CustomError("abc");
    },
    throwDOMException() {
      throw new DOMException("abc", "AbortError");
    },
  };

  const names = Object.keys(thrower) as (keyof typeof thrower)[];
  for (const name of names) {
    it(`${name}() should have a stack with the function and line`, () => {
      let error: any;
      try {
        thrower[name]();
      } catch (e) {
        error = e;
      }
      expect(error.stack).toMatch(
        new RegExp(`at .*${name} \\(.*exceptions\\.test\\.\\w+:\\d+`)
      );
    });
  }

  it("should be undefined for an object that is not an error", () => {
    expect(Object.create(Error.prototype).stack).toBeUndefined();
  });

  it("should be assignable", () => {
    const error = new Error("abc");
    error.stack = "def";
    expect(error.stack).toEqual("def");
  });

  it("should allow Error.prepareStackTrace to return a non-string", () => {
    const original = Error.prepareStackTrace;
    let error: any;
    Error.prepareStackTrace = (_, callSites) => callSites;
    try {
      structuredClone(() => {});
    } catch (e) {
      error = e;
    } finally {
      Error.prepareStackTrace = original;
    }
    expect(error.name).toEqual("DataCloneError");
  });
});
