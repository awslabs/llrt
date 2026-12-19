(() => {
  const kCustom = Symbol.for("nodejs.util.promisify.custom");

  function promisify(original) {
    if (typeof original !== "function") {
      throw new TypeError(
        'The "original" argument must be of type function'
      );
    }
    const custom = original[kCustom];
    if (custom !== undefined) {
      if (typeof custom !== "function") {
        throw new TypeError(
          'The "util.promisify.custom" argument must be of type function'
        );
      }
      return Object.defineProperty(custom, kCustom, {
        value: custom,
        enumerable: false,
        writable: false,
        configurable: true,
      });
    }
    function fn(...args) {
      return new Promise((resolve, reject) => {
        original.call(this, ...args, (err, value) => {
          if (err) {
            return reject(err);
          }
          resolve(value);
        });
      });
    }
    Object.setPrototypeOf(fn, Object.getPrototypeOf(original));
    Object.defineProperty(fn, kCustom, {
      value: fn,
      enumerable: false,
      writable: false,
      configurable: true,
    });
    return Object.defineProperties(
      fn,
      Object.getOwnPropertyDescriptors(original)
    );
  }
  promisify.custom = kCustom;

  function callbackify(original) {
    if (typeof original !== "function") {
      throw new TypeError(
        'The "original" argument must be of type function'
      );
    }
    function callbackified(...args) {
      const cb = args.pop();
      if (typeof cb !== "function") {
        throw new TypeError("The last argument must be of type function");
      }
      Reflect.apply(original, this, args).then(
        (ret) => queueMicrotask(() => cb(null, ret)),
        (rej) => {
          if (!rej) {
            const err = new Error("Promise was rejected with a falsy value");
            err.reason = rej;
            err.code = "ERR_FALSY_VALUE_REJECTION";
            rej = err;
          }
          queueMicrotask(() => cb(rej));
        }
      );
    }
    Object.defineProperty(callbackified, "name", {
      value: `${original.name}Callbackified`,
      configurable: true,
    });
    return callbackified;
  }

  function deprecate(fn, msg, code) {
    if (typeof fn !== "function") {
      throw new TypeError('The "fn" argument must be of type function');
    }
    let warned = false;
    function deprecated(...args) {
      if (!warned) {
        warned = true;
        if (typeof process === "object" && process.emitWarning) {
          process.emitWarning(msg, "DeprecationWarning", code);
        } else {
          console.error(
            `${code ? `[${code}] ` : ""}DeprecationWarning: ${msg}`
          );
        }
      }
      return new.target
        ? Reflect.construct(fn, args, new.target)
        : Reflect.apply(fn, this, args);
    }
    Object.setPrototypeOf(deprecated, fn);
    if (fn.prototype) {
      deprecated.prototype = fn.prototype;
    }
    return deprecated;
  }

  return { promisify, callbackify, deprecate };
})()
