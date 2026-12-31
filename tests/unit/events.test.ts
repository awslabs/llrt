import defaultImport from "node:events";
import legacyImport from "events";

it("node:events should be the same as events", () => {
  expect(defaultImport).toStrictEqual(legacyImport);
});

const sleep = (millis: number) => new Promise((cb) => setTimeout(cb, millis));

const { EventEmitter } = defaultImport;

describe("EventEmitter", () => {
  it("should use custom EventEmitter", () => {
    let called = 0;
    const symbolA = Symbol();
    const symbolB = Symbol();
    const symbolC = Symbol();
    const callback = () => {
      called++;
    };

    class MyEmitter extends EventEmitter {}
    const myEmitter = new MyEmitter();
    const myEmitter2 = new MyEmitter();

    myEmitter.once("event", function (a, b) {
      expect(a).toEqual("a");
      expect(b).toEqual("b");
      // @ts-ignore
      expect(this instanceof MyEmitter).toBeTruthy();
      // @ts-ignore
      expect(this === myEmitter).toBeTruthy();
      // @ts-ignore
      expect(this !== myEmitter2).toBeTruthy();
      called++;
    });

    myEmitter.on(symbolA, callback);
    myEmitter.on(symbolB, callback);
    myEmitter.on(symbolC, callback);

    myEmitter.emit("event", "a", "b");
    myEmitter.emit(symbolA);
    myEmitter.emit(symbolB);
    myEmitter.emit(symbolC);

    expect(called).toEqual(4);
    expect(myEmitter.eventNames()).toEqual([symbolA, symbolB, symbolC]);

    myEmitter.off(symbolB, callback);

    myEmitter.emit("event", "a", "b");
    myEmitter.emit(symbolA);
    myEmitter.emit(symbolB);
    myEmitter.emit(symbolC);

    expect(called).toEqual(6);
    expect(myEmitter.eventNames()).toEqual([symbolA, symbolC]);
  });

  it("should prepend event listeners", async () => {
    const myEmitter = new EventEmitter();

    const eventsArray: string[] = [];

    myEmitter.addListener("event", () => {
      eventsArray.push("added first");
    });
    myEmitter.prependListener("event", () => {
      eventsArray.push("added to beginning");
    });
    myEmitter.addListener("event", () => {
      eventsArray.push("last");
    });
    myEmitter.prependListener("event", () => {
      eventsArray.push("even before that");
    });

    myEmitter.emit("event");

    expect(eventsArray).toEqual([
      "even before that",
      "added to beginning",
      "added first",
      "last",
    ]);
  });

  it("should handle crash in event handler", () => {
    const emitter = new EventEmitter();

    emitter.on("data", () => {
      throw new Error("error");
    });

    expect(() => {
      emitter.emit("data", 123);
    }).toThrow();
  });

  it("should throw an error event without a listener", () => {
    const emitter = new EventEmitter();
    const error = new RangeError("not handled");
    let thrown: any;
    try {
      emitter.emit("error", error);
    } catch (e) {
      thrown = e;
    }
    expect(thrown).toBe(error);

    for (const args of [["text"], []]) {
      try {
        thrown = undefined;
        emitter.emit("error", ...args);
      } catch (e) {
        thrown = e;
      }
      expect(thrown).toBeInstanceOf(Error);
      expect(thrown.code).toEqual("ERR_UNHANDLED_ERROR");
      expect(thrown.context).toEqual(args[0]);
    }

    const received: unknown[] = [];
    emitter.once("error", (e) => received.push(e));
    expect(emitter.emit("error", error)).toBe(true);
    expect(received).toEqual([error]);
    expect(() => emitter.emit("error", error)).toThrow("not handled");
  });

  it("should convert event names to strings", () => {
    const emitter = new EventEmitter();
    const received: unknown[] = [];
    emitter.on(1 as any, (value) => received.push(value));
    expect(emitter.emit("1", "a")).toBe(true);
    expect(emitter.emit(1 as any, "b")).toBe(true);
    expect(received).toEqual(["a", "b"]);
    expect(emitter.eventNames()).toEqual(["1"]);
  });

  it("should remove the listener that was added last", () => {
    const emitter = new EventEmitter();
    const order: string[] = [];
    const a = () => order.push("a");
    emitter.on("event", a);
    emitter.on("event", () => order.push("b"));
    emitter.on("event", a);
    emitter.off("event", a);
    emitter.emit("event");
    expect(order).toEqual(["a", "b"]);
  });

  it("should handle events emitted recursively", (done) => {
    const ee = new EventEmitter();

    ee.on("test", () => {
      ee.emit("test2");
    });

    ee.on("test2", done);

    ee.emit("test");
  });
});

describe("EventEmitter listeners API", () => {
  it("should return listeners, rawListeners and honor listenerCount listener arg", () => {
    const ee = new EventEmitter();
    const a = () => {};
    const b = () => {};
    ee.on("x", a);
    ee.once("x", b);
    ee.on("x", a);
    expect(ee.listeners("x").length).toBe(3);
    expect(ee.listeners("x")[0]).toBe(a);
    expect(ee.rawListeners("x").length).toBe(3);
    expect(ee.listeners("none")).toEqual([]);
    expect(ee.listenerCount("x")).toBe(3);
    expect(ee.listenerCount("x", a)).toBe(2);
    expect(ee.listenerCount("x", b)).toBe(1);
  });

  it("should get and set max listeners", () => {
    const ee = new EventEmitter();
    expect(ee.getMaxListeners()).toBe(10);
    expect(ee.setMaxListeners(20)).toBe(ee);
    expect(ee.getMaxListeners()).toBe(20);
    expect(new EventEmitter().getMaxListeners()).toBe(10);
    expect(() => ee.setMaxListeners(-1)).toThrow(RangeError);
  });
});

describe("AbortSignal & AbortController", () => {
  it("should set abort reason on AbortSignal", () => {
    const abortController = new AbortController();
    const signal = abortController.signal;

    abortController.abort("cancelled");

    expect(signal.aborted).toEqual(true);
    expect(signal.reason).toEqual("cancelled");
  });

  it("should throw DomException on timeout", async () => {
    const signal = AbortSignal.timeout(5);
    expect(signal.aborted).toBe(false);

    await sleep(10);
    expect(signal.aborted).toBe(true);
    //@ts-ignore
    expect(signal.reason).toBeInstanceOf(DOMException);
    expect(signal.reason.name).toBe("TimeoutError");
  });

  it("should abort if any signal is aborted asynchronously", async () => {
    let signal = AbortSignal.timeout(5);
    let ctrl = new AbortController();
    //@ts-ignore
    let new_signal: AbortSignal = AbortSignal.any([signal, ctrl.signal]);

    expect(new_signal.aborted).toBe(false);

    await sleep(10);
    expect(new_signal.aborted).toBe(true);
  });

  it("should only emit aborted once", () => {
    let ctrl = new AbortController();
    let count = 0;
    ctrl.signal.onabort = () => {
      count++;
    };
    expect(ctrl.signal.onabort).toEqual(expect.any(Function));
    ctrl.abort();
    expect(ctrl.signal.onabort).toEqual(expect.any(Function)); //keep listener
    ctrl.abort();
    ctrl.abort();
    expect(count).toBe(1);
  });
});

describe("EventTarget", () => {
  it("should execute event listeners", () => {
    const myTarget = new EventTarget();

    const eventsArray: string[] = [];

    myTarget.addEventListener("event", () => {
      eventsArray.push("1st");
    });
    myTarget.addEventListener(
      "event",
      () => {
        eventsArray.push("2nd");
      },
      { once: true }
    );

    myTarget.dispatchEvent(new CustomEvent("event"));
    expect(eventsArray).toEqual(["1st", "2nd"]);

    myTarget.dispatchEvent(new CustomEvent("event"));
    expect(eventsArray).toEqual(["1st", "2nd", "1st"]);
  });
});

describe("Event", () => {
  it("globalThis should have a Event", () => {
    const myEvent = new Event("test");

    expect(myEvent.type).toEqual("test");
    expect(myEvent.bubbles).toBeFalsy();
    expect(myEvent.cancelable).toBeFalsy();
    expect(myEvent.composed).toBeFalsy();
  });
  it("Event should have options", () => {
    const myEvent = new Event("test", {
      bubbles: true,
      cancelable: true,
      composed: true,
    });

    expect(myEvent.bubbles).toBeTruthy();
    expect(myEvent.cancelable).toBeTruthy();
    expect(myEvent.composed).toBeTruthy();
  });
});
