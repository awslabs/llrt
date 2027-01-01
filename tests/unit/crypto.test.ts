import defaultImport from "node:crypto";
import legacyImport from "crypto";

it("node:crypto should be the same as crypto", () => {
  expect(defaultImport).toStrictEqual(legacyImport);
});

const {
  createHash,
  createHmac,
  randomBytes,
  randomInt,
  randomUUID,
  randomFillSync,
  randomFill,
  getRandomValues,
  webcrypto,
} = defaultImport;

describe("crypto object/module", () => {
  it("should have a createHash()", () => {
    expect(crypto.createHash).toBeDefined();
    expect(createHash).toBeDefined();
  });
  it("should have a createHmac()", () => {
    expect(globalThis.crypto.createHmac).toBeDefined();
    expect(createHmac).toBeDefined();
  });
  it("should have a randomBytes()", () => {
    expect(globalThis.crypto.randomBytes).toBeDefined();
    expect(randomBytes).toBeDefined();
  });
  it("should have a randomInt()", () => {
    expect(globalThis.crypto.randomInt).toBeDefined();
    expect(randomInt).toBeDefined();
  });
  it("should have a randomUUID()", () => {
    expect(globalThis.crypto.randomUUID).toBeDefined();
    expect(randomUUID).toBeDefined();
  });
  it("should have a randomFillSync()", () => {
    expect(globalThis.crypto.randomFillSync).toBeDefined();
    expect(randomFillSync).toBeDefined();
  });
  it("should have a randomFill()", () => {
    expect(globalThis.crypto.randomFill).toBeDefined();
    expect(randomFill).toBeDefined();
  });
  it("should have a webcrypto and should be equal to globalThis.crypto", () => {
    expect(webcrypto).toBeDefined();
    expect(webcrypto === globalThis.crypto).toBeTruthy();
    expect(webcrypto).toStrictEqual(globalThis.crypto);
  });
});

describe("Hashing", () => {
  it("should hash to sha256 with b64 encoding", () => {
    let hash = createHash("sha256").update("message").digest("base64");
    expect(hash).toEqual("q1MKE+RZFJgrefm34/uplM/R8/si9xzqGvvwK0YMbR0=");
  });

  it("should hash to sha256 with hex encoding", () => {
    let hash = createHash("sha256").update("message").digest("hex");
    expect(hash).toEqual(
      "ab530a13e45914982b79f9b7e3fba994cfd1f3fb22f71cea1afbf02b460c6d1d"
    );
  });

  it("should hash to hmac-sha256 with b64 encoding", () => {
    let hash = createHmac("sha256", "key").update("message").digest("base64");
    expect(hash).toEqual("bp7ym3X//Ft6uuUn1Y/a2y/kLnIZARl2kXNDBl9Y7Uo=");
  });

  it("should hash to hmac-sha256 with hex encoding", () => {
    let hash = createHmac("sha256", "key").update("message").digest("hex");
    expect(hash).toEqual(
      "6e9ef29b75fffc5b7abae527d58fdadb2fe42e7219011976917343065f58ed4a"
    );
  });

  it("should hash to hmac-md5 with hex encoding", () => {
    let hash = createHmac("md5", "key").update("message").digest("hex");
    expect(hash).toEqual("4e4748e62b463521f6775fbf921234b5");
  });

  it("should hash to sha256 with b64url encoding", () => {
    let hash = createHash("sha256").update("message").digest("base64url");
    expect(hash).toEqual("q1MKE-RZFJgrefm34_uplM_R8_si9xzqGvvwK0YMbR0");
  });

  it("should hash to hmac-sha256 with b64url encoding", () => {
    let hash = createHmac("sha256", "key")
      .update("message")
      .digest("base64url");
    expect(hash).toEqual("bp7ym3X__Ft6uuUn1Y_a2y_kLnIZARl2kXNDBl9Y7Uo");
  });

  it("should hash to md5 with latin1 and binary encoding", () => {
    const expected = Buffer.from("78e731027d8fd50ed642340b7c9a63b3", "hex");
    let latin1 = createHash("md5")
      .update("message")
      .digest("latin1" as any);
    let binary = createHash("md5").update("message").digest("binary");
    expect(latin1).toEqual(expected.toString("latin1"));
    expect(binary).toEqual(expected.toString("latin1"));
  });

  it("should accept digest encodings case-insensitively", () => {
    let hash = createHash("sha256")
      .update("message")
      .digest("HEX" as any);
    expect(hash).toEqual(
      "ab530a13e45914982b79f9b7e3fba994cfd1f3fb22f71cea1afbf02b460c6d1d"
    );
  });

  it("should return a Buffer for the buffer and unknown digest encodings", () => {
    let buffer = createHash("sha256")
      .update("message")
      .digest("buffer" as any);
    let unknown = createHash("sha256")
      .update("message")
      .digest("nope" as any);
    expect(Buffer.isBuffer(buffer)).toBeTruthy();
    expect(Buffer.isBuffer(unknown)).toBeTruthy();
    expect(buffer.length).toEqual(32);
    expect(unknown.length).toEqual(32);
  });

  it("should decode strings with the input encoding in hash.update", () => {
    const expected =
      "ab530a13e45914982b79f9b7e3fba994cfd1f3fb22f71cea1afbf02b460c6d1d";
    const update = (data: string, encoding: any) =>
      createHash("sha256").update(data, encoding).digest("hex");

    expect(update("6d657373616765", "hex")).toEqual(expected);
    expect(update("6d657373616765", "HEX")).toEqual(expected);
    expect(update("bWVzc2FnZQ==", "base64")).toEqual(expected);
    expect(update("bWVzc2FnZQ", "base64url")).toEqual(expected);
    expect(update("caf\u00e9", "latin1")).toEqual(
      "dafd66c0b98965e688be1fc12942c09f0350e6be0685017c3f234e97d0adc92e"
    );
    expect(update("message", "utf16le")).toEqual(
      "02a8dba95765283eef4f2c17a83e84d17fac88ccb83cb5f2212dedcfd4df8420"
    );
  });

  it("should decode strings with the input encoding in hmac.update", () => {
    let hash = createHmac("sha256", "key")
      .update("mess")
      .update("616765", "hex")
      .digest("hex");
    expect(hash).toEqual(
      "6e9ef29b75fffc5b7abae527d58fdadb2fe42e7219011976917343065f58ed4a"
    );
  });

  it("should use utf8 for missing and unknown input encodings", () => {
    for (const encoding of ["utf8", undefined, null, "", "nope"] as any[]) {
      let hash = createHash("sha256")
        .update("caf\u00e9", encoding)
        .digest("hex");
      expect(hash).toEqual(
        "850f7dc43910ff890f8879c0ed26fe697c93a067ad93a7d50f466a7028a9bf4e"
      );
    }
  });

  it("should use utf8 for an input encoding with a lone surrogate", () => {
    for (const encoding of ["\ud800", "hex\udc00"] as any[]) {
      const hash = createHash("sha256")
        .update("caf\u00e9", encoding)
        .digest("hex");
      expect(hash).toEqual(
        "850f7dc43910ff890f8879c0ed26fe697c93a067ad93a7d50f466a7028a9bf4e"
      );

      const hmac = createHmac("sha256", "key")
        .update("caf\u00e9", encoding)
        .digest("hex");
      expect(hmac).toEqual(
        "d16d57e1f4e2beb8dfeb4c1f56a05ba9d1df33457de1058444369792bc7d8a78"
      );
    }
  });

  it("should accept the ucs2, ucs-2, binary and ascii input encodings", () => {
    const utf16le = [
      "8c9f3eed8d0b4c75bdde53bf22d847cb5a1b1318e9d5ce0186142c5602ca9baa",
      "4b09263f94cd259ce8b833e5226b6ff3aeb3d60747698e94d83fae9564309124",
    ];
    const latin1 = [
      "dafd66c0b98965e688be1fc12942c09f0350e6be0685017c3f234e97d0adc92e",
      "c4ec4a7750c4d6ba8a3b8945cd7b4bf01a6599ca047d13dc7ef8857d02a78d3a",
    ];
    for (const [encoding, expected] of [
      ["ucs2", utf16le],
      ["ucs-2", utf16le],
      ["binary", latin1],
      ["ascii", latin1],
    ] as const) {
      const digests = [createHash("sha256"), createHmac("sha256", "key")].map(
        (hash) => hash.update("caf\u00e9", encoding).digest("hex")
      );
      expect(digests).toEqual(expected);
    }
  });

  it("should keep the earlier data when an update rejects odd-length hex", () => {
    for (const [hash, expected] of [
      [
        createHash("sha256"),
        "ab530a13e45914982b79f9b7e3fba994cfd1f3fb22f71cea1afbf02b460c6d1d",
      ],
      [
        createHmac("sha256", "key"),
        "6e9ef29b75fffc5b7abae527d58fdadb2fe42e7219011976917343065f58ed4a",
      ],
    ] as const) {
      hash.update("mess");
      expect(() => hash.update("616", "hex")).toThrow();
      expect(hash.update("616765", "hex").digest("hex")).toEqual(expected);
    }
  });

  it("should ignore the input encoding for binary data", () => {
    let hash = createHash("sha256")
      .update(new Uint8Array([1, 2, 3]) as any, "hex")
      .digest("hex");
    expect(hash).toEqual(
      "039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81"
    );
  });
});

describe("random", () => {
  it("should generate a random buffer synchronously using randomFillSync", () => {
    const buffer = randomFillSync(Buffer.alloc(16));
    expect(buffer.length).toEqual(16);
  });

  it("should generate a random buffer asynchronously using randomFill", (done) => {
    randomFill(Buffer.alloc(16), (err, buffer) => {
      expect(err).toBeNull();
      expect(buffer.length).toEqual(16);
      done();
    });
  });

  it("should generate random bytes synchronously into a Uint8Array using randomFillSync", () => {
    const uint8Array = new Uint8Array(16);
    randomFillSync(uint8Array);
    expect(uint8Array.length).toEqual(16);
    for (const byte of uint8Array) {
      expect(byte >= 0 && byte <= 255).toBeTruthy();
    }
  });

  it("should generate random bytes asynchronously into a DataView using randomFill", (done) => {
    const dataView = new DataView(new ArrayBuffer(32));
    randomFill(dataView, (err, buffer) => {
      expect(err).toBeNull();
      expect(buffer.buffer).toEqual(dataView.buffer);
      expect(dataView.byteLength).toEqual(32);
      for (let i = 0; i < 32; i++) {
        expect(
          dataView.getUint8(i) >= 0 && dataView.getUint8(i) <= 255
        ).toBeTruthy();
      }
      done();
    });
  });

  it("should fill only the requested view range for a typed array with a non-zero byteOffset", () => {
    const backing = new ArrayBuffer(64);
    const view = new Uint8Array(backing, 16, 32);
    view.fill(0);
    randomFillSync(view, 20);
    // Bytes before the fill offset must remain untouched.
    for (let i = 0; i < 20; i++) {
      expect(view[i]).toEqual(0);
    }
    // The rest of the backing buffer (outside the view) must be untouched too.
    const full = new Uint8Array(backing);
    for (let i = 0; i < 16; i++) {
      expect(full[i]).toEqual(0);
    }
  });

  it("should throw a RangeError instead of crashing when offset exceeds the view length", () => {
    const backing = new ArrayBuffer(64);
    const view = new Uint8Array(backing, 16, 32);
    expect(() => {
      randomFillSync(view, 100);
    }).toThrow(RangeError);
  });

  it("should throw a RangeError instead of crashing when size + offset exceeds the view length", () => {
    const backing = new ArrayBuffer(64);
    const view = new Uint8Array(backing, 16, 32);
    expect(() => {
      randomFillSync(view, 0, 100);
    }).toThrow(RangeError);
  });

  it("should generate a random UUID using randomUUID", () => {
    const uuid = randomUUID();
    expect(uuid.length).toEqual(36);
    const uuidRegex =
      /^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$/;
    expect(uuid).toMatch(uuidRegex);
  });

  it("should generate a random bytes buffer using randomBytes", () => {
    const buffer = randomBytes(16);
    expect(buffer).toBeInstanceOf(Buffer);
    expect(buffer.length).toEqual(16);
  });

  it("should generate a random int using randomInt", () => {
    // Do it 10 times, to make sure we respect min and max
    for (const number of [...Array(10).keys()]) {
      const randomInteger = randomInt(
        Number.MAX_SAFE_INTEGER - 1,
        Number.MAX_SAFE_INTEGER
      );
      expect(typeof randomInteger).toEqual("number");
      expect(Number.MAX_SAFE_INTEGER - 1).toEqual(randomInteger);
      expect(typeof randomInteger).toEqual("number");
    }

    // Do it 20 times to make sure we never get values outside the range
    for (const number of [...Array(20).keys()]) {
      const randomInteger = randomInt(0, 5);
      expect(randomInteger).toBeLessThan(5);
      expect(randomInteger).toBeGreaterThanOrEqual(0);
    }
  });

  it("should throw a RangeError if max is not greater than min in randomInt", () => {
    expect(() => randomInt(0)).toThrow(RangeError);
    expect(() => randomInt(-1)).toThrow(RangeError);
    expect(() => randomInt(5, 5)).toThrow(RangeError);
    expect(() => randomInt(5, 2)).toThrow(RangeError);
  });

  it("should generate random bytes synchronously into a Int8Array using getRandomValues", () => {
    const int8Array = new Int8Array(10);
    getRandomValues(int8Array);
    expect(int8Array.length).toEqual(10);
    for (const byte of int8Array) {
      expect(byte >= -0x80 && byte <= 0x7f).toBeTruthy();
    }
  });

  it("should generate random bytes synchronously into a Uint8Array using getRandomValues", () => {
    const uint8Array = new Uint8Array(10);
    getRandomValues(uint8Array);
    expect(uint8Array.length).toEqual(10);
    for (const byte of uint8Array) {
      expect(byte >= 0x00 && byte <= 0xff).toBeTruthy();
    }
  });

  it("should generate random bytes synchronously into a Uint8ClampedArray using getRandomValues", () => {
    const uint8ClampedArray = new Uint8ClampedArray(10);
    getRandomValues(uint8ClampedArray);
    expect(uint8ClampedArray.length).toEqual(10);
    for (const byte of uint8ClampedArray) {
      expect(byte >= 0x00 && byte <= 0xff).toBeTruthy();
    }
  });

  it("should generate random bytes synchronously into a Int16Array using getRandomValues", () => {
    const int16Array = new Int16Array(10);
    getRandomValues(int16Array);
    expect(int16Array.length).toEqual(10);
    for (const byte of int16Array) {
      expect(byte >= -0x8000 && byte <= 0x7fff).toBeTruthy();
    }
  });

  it("should generate random bytes synchronously into a Uint16Array using getRandomValues", () => {
    const uint16Array = new Uint16Array(10);
    getRandomValues(uint16Array);
    expect(uint16Array.length).toEqual(10);
    for (const byte of uint16Array) {
      expect(byte >= 0x0000 && byte <= 0xffff).toBeTruthy();
    }
  });

  it("should generate random bytes synchronously into a Int32Array using getRandomValues", () => {
    const int32Array = new Int32Array(10);
    getRandomValues(int32Array);
    expect(int32Array.length).toEqual(10);
    for (const byte of int32Array) {
      expect(byte >= -0x80000000 && byte <= 0x7fffffff).toBeTruthy();
    }
  });

  it("should generate random bytes synchronously into a Uint32Array using getRandomValues", () => {
    const uint32Array = new Uint32Array(10);
    getRandomValues(uint32Array);
    expect(uint32Array.length).toEqual(10);
    for (const byte of uint32Array) {
      expect(byte >= 0x00000000 && byte <= 0xffffffff).toBeTruthy();
    }
  });

  it("should be an error, if it exceeds 65536 bytes", () => {
    const int8Array = new BigInt64Array(65536 / 8 + 1);
    let errorMessage = "";
    try {
      getRandomValues(int8Array);
    } catch (ex: any) {
      errorMessage = ex.message;
    }
    expect(errorMessage).toEqual("The requested length exceeds 65,536 bytes");
  });
});

describe("string-hasher shim", () => {
  // Mirrors shims/string-hasher.js
  const stringHasher = async (checksumAlgorithmFn: any, body: any) => {
    const hash = new checksumAlgorithmFn();
    if (body instanceof Blob) {
      hash.update(new Uint8Array(await body.arrayBuffer()));
    } else {
      hash.update(body);
    }
    return hash.digest();
  };

  class SumHasher {
    sum = 0;
    update(data: any) {
      for (let i = 0; i < data.length; i++)
        this.sum = (this.sum + data[i]) & 0xff;
    }
    digest() {
      return this.sum;
    }
  }

  it("hashes a Blob body to the same digest as the raw bytes", async () => {
    const bytes = new TextEncoder().encode("hello world checksum test");
    const expected = await stringHasher(SumHasher, bytes);
    const fromBlob = await stringHasher(SumHasher, new Blob([bytes]));

    expect(fromBlob).toEqual(expected);
    expect(fromBlob).not.toEqual(0); // would be 0 with the old ArrayBuffer bug
  });
});
