import defaultImport from "node:buffer";
import legacyImport from "buffer";

it("node:buffer should be the same as buffer", () => {
  expect(defaultImport).toStrictEqual(legacyImport);
});

const { Buffer } = defaultImport;

describe("Buffer.alloc", () => {
  it("should create a buffer with specified size and fill with zeros (default fill)", () => {
    const size = 10;
    const buffer = Buffer.alloc(size);

    expect(buffer.length).toEqual(size);

    for (const byte of buffer) {
      expect(byte).toEqual(0);
    }
  });

  it("should create a buffer with specified size and fill with a string value", () => {
    const size = 8;
    const fillString = "abc";
    const buffer = Buffer.alloc(size, fillString);

    expect(buffer.toString()).toEqual("abcabcab");
  });

  it("should create a buffer with specified size and fill with an encoded string value", () => {
    const size = 8;
    const fillString = "616263";
    const buffer = Buffer.alloc(size, fillString, "hex");

    expect(buffer.toString()).toEqual("abcabcab");
  });

  it("should create a buffer with specified size and fill with a Buffer value", () => {
    const size = 6;
    const fillBuffer = Buffer.from([1, 2, 3]);
    const buffer = Buffer.alloc(size, fillBuffer);

    expect(buffer).toStrictEqual(Buffer.from([1, 2, 3, 1, 2, 3]));
  });

  it("should create a buffer with specified size and fill with a Uint8Array value", () => {
    const size = 5;
    const fillUint8Array = new Uint8Array([5, 10, 15]);
    const buffer = Buffer.alloc(size, fillUint8Array);

    expect(buffer).toStrictEqual(Buffer.from([5, 10, 15, 5, 10]));
  });

  it("should create a buffer with specified size and fill with an integer value", () => {
    const size = 4;
    const fillInteger = 42;
    const buffer = Buffer.alloc(size, fillInteger);

    for (const byte of buffer) {
      expect(byte).toEqual(fillInteger);
    }
  });

  it("should throw an error when fill argument is invalid", () => {
    const size = 10;
    let buffer = Buffer.alloc(size, true as any);
    for (const byte of buffer) {
      expect(byte).toEqual(0);
    }
  });
});

describe("Buffer.allocUnsafe", () => {
  it("should create a buffer of the specified size", () => {
    const size = 10;
    const buffer = Buffer.allocUnsafe(size);

    expect(buffer.length).toEqual(size);
    for (const byte of buffer) {
      expect(byte).toBeDefined();
    }
  });

  it("should create an empty buffer when size is 0", () => {
    const size = 0;
    const buffer = Buffer.allocUnsafe(size);

    expect(buffer.length).toEqual(size);
  });

  it("should throw a TypeError when size is negative", () => {
    expect(() => {
      const size = -1;
      const buffer = Buffer.allocUnsafe(size);
    }).toThrow(TypeError);
  });
});

describe("Buffer.allocUnsafeSlow", () => {
  it("should create a buffer of the specified size", () => {
    const size = 10;
    const buffer = Buffer.allocUnsafeSlow(size);

    expect(buffer.length).toEqual(size);
    for (const byte of buffer) {
      expect(byte).toBeDefined();
    }
  });

  it("should create an empty buffer when size is 0", () => {
    const size = 0;
    const buffer = Buffer.allocUnsafeSlow(size);

    expect(buffer.length).toEqual(size);
  });

  it("should throw a TypeError when size is negative", () => {
    expect(() => {
      const size = -1;
      const buffer = Buffer.allocUnsafeSlow(size);
    }).toThrow(TypeError);
  });
});

describe("Buffer.byteLength", () => {
  it("should return the correct byte length for ASCII string", () => {
    const length = Buffer.byteLength("Hello");

    expect(length).toEqual(5);
  });

  it("should return the correct byte length for UTF-8 string", () => {
    const length = Buffer.byteLength("👋");

    expect(length).toEqual(4);
  });

  it("should return the correct byte length for UTF-8 string", () => {
    const length = Buffer.byteLength("你好");

    expect(length).toEqual(6);
  });

  it("should return the correct byte length for a buffer", () => {
    const buffer = Buffer.from([1, 2, 3, 4, 5]);
    const length = Buffer.byteLength(buffer);

    expect(length).toEqual(5);
  });

  it("should return the correct byte length for a hex-encoded string", () => {
    const length = Buffer.byteLength("deadbeef", "hex");

    expect(length).toEqual(4);
  });

  it("should return the correct byte length for a base64-encoded string", () => {
    const length = Buffer.byteLength("SGVsbG8gV29ybGQ=", "base64");

    expect(length).toEqual(11);
  });
});

describe("Buffer.concat", () => {
  it("should concatenate buffers", () => {
    const buffer1 = Buffer.from("Hello");
    const buffer2 = Buffer.from(" ");
    const buffer3 = Buffer.from("World");
    const resultBuffer = Buffer.concat([buffer1, buffer2, buffer3]);

    expect(resultBuffer.toString()).toEqual("Hello World");
  });

  it("should handle empty buffers in the array", () => {
    const buffer1 = Buffer.from("Hello");
    const buffer2 = Buffer.from("");
    const buffer3 = Buffer.from("World");
    const resultBuffer = Buffer.concat([buffer1, buffer2, buffer3]);

    expect(resultBuffer.toString()).toEqual("HelloWorld");
  });

  it("should handle an array with a single buffer", () => {
    const buffer = Buffer.from("SingleBuffer");
    const resultBuffer = Buffer.concat([buffer]);

    expect(resultBuffer.toString()).toEqual("SingleBuffer");
  });

  it("should handle an empty array of buffers", () => {
    const resultBuffer = Buffer.concat([]);

    expect(resultBuffer.toString()).toEqual("");
  });

  it("should throw an error when the list contains a non-buffer", () => {
    expect(() => {
      const buffer1 = Buffer.from("Hello");
      const invalidBuffer = "InvalidBuffer";
      Buffer.concat([buffer1, invalidBuffer as any]);
    }).toThrow(TypeError);
  });

  it("should throw an error when the totalLength is too large", () => {
    expect(() => {
      const buffer1 = Buffer.from("Hello");
      const buffer2 = Buffer.alloc(2 ** 32); // 1 GB buffer
      Buffer.concat([buffer1, buffer2], 2 ** 33); // totalLength exceeding maximum allowed
    }).toThrow(RangeError);
  });

  it("should zero-pad the result when totalLength exceeds the combined length", () => {
    const buffer = Buffer.concat([Buffer.from([1, 2, 3])], 10);
    expect(buffer.length).toBe(10);
    expect(Array.from(buffer)).toEqual([1, 2, 3, 0, 0, 0, 0, 0, 0, 0]);
  });

  it("should concatenate buffers with specified totalLength", () => {
    const buffer1 = Buffer.from("123");
    const buffer2 = Buffer.from("4567");
    const buffer3 = Buffer.from("89");
    const resultBuffer = Buffer.concat([buffer1, buffer2, buffer3], 4);

    expect(resultBuffer.toString()).toEqual("1234");

    const resultBuffer2 = Buffer.concat([buffer1, buffer2, buffer3], 3);

    expect(resultBuffer2.toString()).toEqual("123");
  });

  it("should truncate the result when totalLength is less than the actual length of concatenated buffers", () => {
    const buffer1 = Buffer.from("Hello");
    const buffer2 = Buffer.from("World");
    const resultBuffer = Buffer.concat([buffer1, buffer2], 7);

    expect(resultBuffer.toString()).toEqual("HelloWo");
    expect(resultBuffer.length).toEqual(7);
  });
});

describe("Buffer.from", () => {
  it("should create a buffer from a string with utf-8 encoding", () => {
    const input = "Hello, world!";
    const buffer = Buffer.from(input, "utf-8");

    expect(buffer.toString()).toEqual(input);
  });

  it("should create a buffer from an array of bytes", () => {
    const byteArray = [65, 66, 67, 68, 69]; // ASCII values of A, B, C, D, E
    const buffer = Buffer.from(byteArray);

    for (let i = 0; i < byteArray.length; i++) {
      expect(buffer[i]).toEqual(byteArray[i]);
    }
  });

  it("should create a buffer from a string with base64 encoding", () => {
    const input = "SGVsbG8sIHdvcmxkIQ==";
    const buffer = Buffer.from(input, "base64");
    expect(buffer.toString()).toEqual("Hello, world!");

    const input2 = "SGVsbG8sIHdvcmxkIQ";
    const buffer2 = Buffer.from(input2, "base64");
    expect(buffer2.toString()).toEqual("Hello, world!");
  });

  it("should create a buffer from a string with base64 encoding that contains / or +", () => {
    const input = "PD8+MTIz";
    const buffer = Buffer.from(input, "base64");
    expect(buffer.toString()).toEqual("<?>123");

    const input3 = "PD8/PjEyMw==";
    const buffer3 = Buffer.from(input3, "base64");
    expect(buffer3.toString()).toEqual("<??>123");
  });

  // https://en.wikipedia.org/wiki/Base64#URL_applications
  it("should create a buffer from a string with URL safe base64 encoding that contains _ or -", () => {
    const input = "PD8-MTIz";
    const buffer = Buffer.from(input, "base64");
    expect(buffer.toString()).toEqual("<?>123");

    const input3 = "PD8_PjEyMw";
    const buffer3 = Buffer.from(input3, "base64");
    expect(buffer3.toString()).toEqual("<??>123");
  });

  it("should create a buffer from a string with hex encoding", () => {
    const input = "48656c6c6f2c20776f726c6421";
    const buffer = Buffer.from(input, "hex");

    expect(buffer.toString()).toEqual("Hello, world!");
  });

  it("should create a buffer from a single ASCII character in utf16le encoding", () => {
    // ASCII character 'A' (U+0041) = [0x41, 0x00] in utf16le
    const input = "A";
    const buffer = Buffer.from(input, "utf16le");
    expect(buffer.length).toEqual(2);
    expect(buffer[0]).toEqual(0x41);
    expect(buffer[1]).toEqual(0x00);
    expect(buffer.toString("utf16le")).toEqual(input);
  });

  it("should create a buffer from multiple ASCII characters in utf16le encoding", () => {
    const input2 = "Hello";
    const buffer2 = Buffer.from(input2, "utf16le");
    expect(buffer2.length).toEqual(10); // 5 characters * 2 bytes
    expect(buffer2.toString("utf16le")).toEqual(input2);
  });

  it("should create a buffer from a Unicode BMP character in utf16le encoding", () => {
    // Unicode BMP character '中' (U+4E2D) = [0x2D, 0x4E] in utf16le
    const input3 = "中";
    const buffer3 = Buffer.from(input3, "utf16le");
    expect(buffer3.length).toEqual(2);
    expect(buffer3[0]).toEqual(0x2d);
    expect(buffer3[1]).toEqual(0x4e);
    expect(buffer3.toString("utf16le")).toEqual(input3);
  });

  it("should create a buffer from an emoji (astral plane character) in utf16le encoding", () => {
    // Emoji '😀' (U+1F600) = surrogate pair [0xD83D, 0xDE00] = [0x3D, 0xD8, 0x00, 0xDE] in utf16le
    const input4 = "😀";
    const buffer4 = Buffer.from(input4, "utf16le");
    expect(buffer4.length).toEqual(4);
    expect(buffer4[0]).toEqual(0x3d);
    expect(buffer4[1]).toEqual(0xd8);
    expect(buffer4[2]).toEqual(0x00);
    expect(buffer4[3]).toEqual(0xde);
    expect(buffer4.toString("utf16le")).toEqual(input4);
  });

  it("should fail to create a buffer from a portion of a string in utf16le encoding", () => {
    const input4 = "🌍🌎".slice(1);
    expect(() => Buffer.from(input4, "utf16le")).toThrow(
      "Conversion from string failed"
    );
  });

  it("should create a buffer from a portion of an array with offset and length", () => {
    const byteArray = [65, 66, 67, 68, 69]; // ASCII values of A, B, C, D, E
    const offset = 1;
    const length = 3;

    // @ts-ignore
    const buffer = Buffer.from(byteArray, offset, length);

    expect(buffer.length).toEqual(length);
    for (let i = 0; i < length; i++) {
      expect(buffer[i]).toEqual(byteArray[offset + i]);
    }
  });

  it("should handle offset and length overflows", () => {
    const byteArray = [65, 66, 67, 68, 69]; // ASCII values of A, B, C, D, E
    let length = 99;
    let offset = 0;
    // @ts-ignore
    let buffer = Buffer.from(byteArray, offset, length);
    expect(buffer.length).toEqual(byteArray.length);
    for (let i = 0; i < length; i++) {
      expect(buffer[i]).toEqual(byteArray[offset + i]);
    }

    // @ts-ignore
    buffer = Buffer.from(byteArray, 99, 2);
    expect(buffer.length).toEqual(0);

    // @ts-ignore
    buffer = Buffer.from(byteArray, 99, 999);
    expect(buffer.length).toEqual(0);
  });

  it("should use same memory for sub arrays", () => {
    const typedArray = new Uint8Array([65, 66, 67, 68, 69]);

    const a = Buffer.from(typedArray.buffer);
    const b = Buffer.from(typedArray.subarray(1, 4));
    const c = Buffer.from(a);

    expect(a.buffer).toStrictEqual(b.buffer);
    expect(a.toString()).toEqual("ABCDE");
    expect(b.toString()).toEqual("BCD");
    expect(c.toString()).toEqual("ABCDE");

    typedArray.set([70, 71], 1);

    expect(a.toString()).toEqual("AFGDE");
    expect(b.toString()).toEqual("FGD");
    expect(c.toString()).toEqual("ABCDE");
  });
});

describe("Buffer.isBuffer", () => {
  it("should return true when the object being tested is an instance of Buffer", () => {
    const buffer = Buffer.from("Hello, world!");

    expect(Buffer.isBuffer(buffer)).toEqual(true);
  });

  it("should return false when the object being tested is not an instance of Buffer", () => {
    expect(Buffer.isBuffer(false)).toEqual(false);
    expect(Buffer.isBuffer(undefined)).toEqual(false);
    expect(Buffer.isBuffer(null)).toEqual(false);
    expect(Buffer.isBuffer("Buffer")).toEqual(false);
    expect(Buffer.isBuffer(Buffer)).toEqual(false);
  });
});

describe("Buffer.isEncoding", () => {
  it("should return true when input is a valid encoding name", () => {
    expect(Buffer.isEncoding("utf8")).toEqual(true);
    expect(Buffer.isEncoding("hex")).toEqual(true);
    expect(Buffer.isEncoding("base64")).toEqual(true);
    expect(Buffer.isEncoding("buffer")).toEqual(true);
  });

  it("should return false when input is not a valid encoding name", () => {
    expect(Buffer.isEncoding(false as unknown as string)).toEqual(false);
    expect(Buffer.isEncoding(undefined as unknown as string)).toEqual(false);
    expect(Buffer.isEncoding(null as unknown as string)).toEqual(false);
    expect(Buffer.isEncoding("utf8/8")).toEqual(false);
  });

  it("should match Node's accepted encoding set", () => {
    for (const enc of [
      "utf8",
      "utf-8",
      "utf16le",
      "utf-16le",
      "ucs2",
      "ucs-2",
      "latin1",
      "binary",
      "ascii",
      "hex",
      "base64",
      "base64url",
      "UTF8",
    ]) {
      expect(Buffer.isEncoding(enc)).toEqual(true);
    }
    // WHATWG labels that Node does not accept as Buffer encodings.
    for (const enc of ["iso-8859-1", "windows-1252", "utf-16be", "base-64"]) {
      expect(Buffer.isEncoding(enc)).toEqual(false);
    }
  });

  it("should throw Node's TypeError for unknown encodings", () => {
    const unknown = expect.objectContaining({
      name: "TypeError",
      message: "Unknown encoding: nope",
    });
    const nope = "nope" as BufferEncoding;
    expect(() => Buffer.from("aa", nope)).toThrow(unknown);
    expect(() => Buffer.alloc(2, "a", nope)).toThrow(unknown);
    expect(() => Buffer.from("aa").toString(nope)).toThrow(unknown);
    expect(() => Buffer.alloc(2).write("aa", nope)).toThrow(unknown);
    // WHATWG labels are not Buffer encodings.
    expect(() => Buffer.from("aa", "UTF-16BE" as BufferEncoding)).toThrow(
      expect.objectContaining({
        name: "TypeError",
        message: "Unknown encoding: UTF-16BE",
      })
    );
  });

  it("should encode and decode latin1/binary as one byte per code unit", () => {
    // latin1 write: each UTF-16 code unit contributes its low byte.
    expect(Array.from(Buffer.from("café", "latin1"))).toEqual([99, 97, 102, 233]);
    expect(Array.from(Buffer.from("café", "binary"))).toEqual([99, 97, 102, 233]);
    // code units above U+00FF are truncated to their low byte.
    expect(Array.from(Buffer.from("Ē", "latin1"))).toEqual([0x12]);
    // latin1 read: every byte maps to one code unit (no windows-1252 table).
    expect(Buffer.from([0xe9, 0x93, 0x41]).toString("latin1")).toEqual(
      "é\u0093A"
    );
  });

  it("should decode ascii with the high bit unset", () => {
    // Node's ascii decode masks bytes to 7 bits; encode behaves like latin1.
    expect(Buffer.from([0xe9, 0x93, 0x41]).toString("ascii")).toEqual(
      "i\u0013A"
    );
    expect(Array.from(Buffer.from("café", "ascii"))).toEqual([99, 97, 102, 233]);
  });

  it("should support base64url without padding", () => {
    expect(Buffer.from([0xfa, 0xff]).toString("base64url")).toEqual("-v8");
    expect(Array.from(Buffer.from("aGk", "base64url"))).toEqual([104, 105]);
    // url-safe and standard alphabets both decode
    expect(Array.from(Buffer.from("aGk+", "base64url"))).toEqual([104, 105, 62]);
  });

  it("should accept 'buffer' encoding in Buffer.from and stream writes", async () => {
    const buf = Buffer.from("hello", "buffer");
    expect(buf.toString()).toEqual("hello");

    const { Writable } = await import("stream");
    const seen: string[] = [];
    const w = new Writable({
      write(chunk, encoding, cb) {
        seen.push(`${chunk.toString()}|${encoding}`);
        cb();
      },
    });
    await new Promise<void>((resolve) => {
      w.write("a");
      w.end("b", () => resolve());
    });
    expect(seen).toEqual(["a|buffer", "b|buffer"]);
  });
});

// Test prototype methods
describe("copy", () => {
  it("should copy the entire source buffer to the destination buffer", () => {
    const bufSrc = Buffer.from("abcdefghijklmnopqrstuvwxyz");
    const bufDest = Buffer.from("**************************");
    expect(bufSrc.copy(bufDest)).toEqual(26);
    expect(bufDest.toString()).toEqual("abcdefghijklmnopqrstuvwxyz");
  });

  it("should copy the entire source buffer starting from a specified offset in the destination buffer", () => {
    const bufSrc = Buffer.from("abcdefghijklmnopqrstuvwxyz");
    const bufDest = Buffer.from("**************************");
    expect(bufSrc.copy(bufDest, 5)).toEqual(21);
    expect(bufDest.toString()).toEqual("*****abcdefghijklmnopqrstu");
  });

  it("should copy a portion of the source buffer starting from a specified source offset to the destination buffer at a specified offset", () => {
    const bufSrc = Buffer.from("abcdefghijklmnopqrstuvwxyz");
    const bufDest = Buffer.from("**************************");
    expect(bufSrc.copy(bufDest, 5, 10)).toEqual(16);
    expect(bufDest.toString()).toEqual("*****klmnopqrstuvwxyz*****");
  });

  it("should copy a specific range of the source buffer to the destination buffer at a specified offset", () => {
    const bufSrc = Buffer.from("abcdefghijklmnopqrstuvwxyz");
    const bufDest = Buffer.from("**************************");
    expect(bufSrc.copy(bufDest, 5, 10, 15)).toEqual(5);
    expect(bufDest.toString()).toEqual("*****klmno****************");
  });

  it("should return 0 and not modify the destination buffer when the source start index is greater than the source end index", () => {
    const bufSrc = Buffer.from("abcdefghijklmnopqrstuvwxyz");
    const bufDest = Buffer.from("**************************");
    expect(bufSrc.copy(bufDest, 5, 10, 9)).toEqual(0);
    expect(bufDest.toString()).toEqual("**************************");
  });

  it("should return 0 and not modify the destination buffer when targetStart is out of range, instead of crashing", () => {
    const bufSrc = Buffer.from("hello world");
    const bufDest = Buffer.alloc(4);
    expect(bufSrc.copy(bufDest, 100, 0, 5)).toEqual(0);
    expect(bufDest.toString()).toEqual("\u0000\u0000\u0000\u0000");
  });

  it("should throw a RangeError instead of crashing when sourceStart is out of range", () => {
    const bufSrc = Buffer.from("hello world");
    const bufDest = Buffer.alloc(4);
    expect(() => {
      bufSrc.copy(bufDest, 0, 1000);
    }).toThrow(RangeError);
  });

  it("should clamp sourceEnd to the source buffer's length instead of throwing", () => {
    const bufSrc = Buffer.from("hello");
    const bufDest = Buffer.alloc(10);
    expect(bufSrc.copy(bufDest, 0, 0, 1000)).toEqual(5);
    expect(bufDest.toString("utf8", 0, 5)).toEqual("hello");
  });

  it("should copy into the destination view's actual location, not its backing buffer's start", () => {
    const backing = new ArrayBuffer(64);
    const bufSrc = Buffer.from([1, 2, 3, 4, 5]);
    const target = Buffer.from(backing, 40, 10);
    expect(bufSrc.copy(target, 0, 0, 5)).toEqual(5);
    const full = new Uint8Array(backing);
    expect(Array.from(full.slice(0, 5))).toEqual([0, 0, 0, 0, 0]);
    expect(Array.from(full.slice(40, 45))).toEqual([1, 2, 3, 4, 5]);
  });

  it("should bound the copy to the destination view's own length, not its backing buffer's length", () => {
    const backing = new ArrayBuffer(20);
    const view = new Uint8Array(backing, 0, 5);
    const bufSrc = Buffer.from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    expect(bufSrc.copy(view, 0, 0, 10)).toEqual(5);
    const full = new Uint8Array(backing);
    expect(Array.from(full.slice(5, 10))).toEqual([0, 0, 0, 0, 0]);
  });
});

describe("subarray", () => {
  it("should create a subarray from a buffer with the specified start and end indices", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(7, 12);

    expect(subBuffer.toString()).toEqual("world");
  });

  it("should return a subarray from the start index to the end of the buffer when end index is omitted", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(7);

    expect(subBuffer.toString()).toEqual("world!");
  });

  it("should return an empty buffer when the start index equals the end index", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(5, 5);

    expect(subBuffer.length).toEqual(0);
    expect(subBuffer.toString()).toEqual("");
  });

  it("should create a subarray with the same content as the original buffer when start and end indices cover the entire buffer", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(0, buffer.length);

    expect(subBuffer.toString()).toEqual("Hello, world!");
    expect(subBuffer).not.toBe(buffer); // Should be a new buffer, not the original one
  });

  it("should handle negative start and end indices", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(-6, -1);

    expect(subBuffer.toString()).toEqual("world");
  });

  it("should handle out-of-bounds start and end indices", () => {
    const buffer = Buffer.from("Hello, world!");

    const subBuffer1 = buffer.subarray(-100, 5);
    expect(subBuffer1.toString()).toEqual("Hello");

    const subBuffer2 = buffer.subarray(0, 100);
    expect(subBuffer2.toString()).toEqual("Hello, world!");

    const subBuffer3 = buffer.subarray(50, 100);
    expect(subBuffer3.length).toEqual(0);
  });

  it("should share memory with the original buffer", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(0, 5);

    const lowerCaseH = "h".charCodeAt(0);
    subBuffer[0] = lowerCaseH;
    expect(buffer[0]).toEqual(lowerCaseH);
    expect(subBuffer.toString()).toEqual("hello");
  });

  it("should not throw errors when start and end are out of order, but should return an empty buffer", () => {
    const buffer = Buffer.from("Hello, world!");
    const subBuffer = buffer.subarray(10, 5);

    expect(subBuffer.length).toEqual(0);
    expect(subBuffer.toString()).toEqual("");
  });

  it("should create subarray views that share memory with the original Buffer", () => {
    const origin = Buffer.from("Hello, World!");
    const sub = origin.subarray(7, 12);

    expect(origin.toString()).toEqual("Hello, World!");
    expect(sub.toString()).toEqual("World");

    expect(origin.subarray(1, 3).toString()).toEqual("el");
    expect(sub.subarray(1, 3).toString()).toEqual("or");
  });
});

describe("toString", () => {
  it("should convert buffer to a string with utf-8 encoding", () => {
    const input = "Hello, world!";
    const buffer = Buffer.from(input);

    expect(buffer.toString("utf-8")).toEqual(input);
  });

  it("should convert buffer to a string with base64 encoding", () => {
    const input = "SGVsbG8sIHdvcmxkIQ==";
    const buffer = Buffer.from(input, "base64");

    expect(buffer.toString("base64")).toEqual(input);
  });

  it("should convert buffer to a string with hex encoding", () => {
    const input = "48656c6c6f2c20776f726c6421";
    const buffer = Buffer.from(input, "hex");

    expect(buffer.toString("hex")).toEqual(input);
  });

  it("should convert buffer to hex string with hex encoding", () => {
    const buffer = Buffer.from("Hello");
    const hexString = buffer.toString("hex");

    expect(hexString).toEqual("48656c6c6f");
  });

  it("should convert buffer to utf-8 string with start parameter", () => {
    const buffer = Buffer.from("Hello, world!");
    const result = buffer.toString("utf-8", 7);

    expect(result).toEqual("world!");
  });

  it("should convert buffer to utf-8 string with start and end parameters", () => {
    const buffer = Buffer.from("Hello, world!");
    const result = buffer.toString("utf-8", 7, 12);

    expect(result).toEqual("world");
  });

  it("should handle negative start parameter", () => {
    const buffer = Buffer.from("Hello, world!");
    const result = buffer.toString("utf-8", -6);

    expect(result).toEqual("Hello, world!");
  });

  it("should handle negative end parameter", () => {
    const buffer = Buffer.from("Hello, world!");
    const result = buffer.toString("utf-8", 0, -1);

    expect(result).toEqual("");
  });

  it("should handle both negative start and end parameters", () => {
    const buffer = Buffer.from("Hello, world!");
    const result = buffer.toString("utf-8", -6, -1);

    expect(result).toEqual("");
  });
});

describe("write", () => {
  it("should write a UTF-8 string into a buffer and return the correct byte length", () => {
    const buf1 = Buffer.alloc(15);
    expect(buf1.write("こんにちは", "utf-8")).toEqual(15); // "こんにちは" means 'hello' in japanese.
    expect(buf1.toString("utf8")).toEqual("こんにちは");
  });

  it("should write a hex string into a buffer and correctly convert it to UTF-8", () => {
    const buf2 = Buffer.alloc(15);
    expect(buf2.write("68656c6c6f", "hex")).toEqual(5); // 68656c6c6f -> 'hello'
    expect(buf2.toString("utf8").substring(0, 5)).toEqual("hello");
  });

  it("should write a UTF-8 string into a buffer with an explicit offset of 0", () => {
    const buf1 = Buffer.alloc(15);
    expect(buf1.write("こんにちは", 0, "utf-8")).toEqual(15);
    expect(buf1.toString("utf8")).toEqual("こんにちは");
  });

  it("should write a hex string into a buffer with an explicit offset of 0", () => {
    const buf2 = Buffer.alloc(15);
    expect(buf2.write("68656c6c6f", 0, "hex")).toEqual(5);
    expect(buf2.toString("utf8").substring(0, 5)).toEqual("hello");
  });

  it("should write a UTF-8 string at offset 12 and store only part of it", () => {
    const buf1 = Buffer.alloc(15);
    expect(buf1.write("こんにちは", 12, "utf-8")).toEqual(3);
    expect(buf1.toString("utf8").substring(12)).toEqual("こ");
  });

  it("should write a hex string at offset 12 and store only part of it", () => {
    const buf2 = Buffer.alloc(15);
    expect(buf2.write("68656c6c6f", 12, "hex")).toEqual(3);
    expect(buf2.toString("utf8").substring(12)).toEqual("hel");
  });

  it("should write only the first 3 bytes of a UTF-8 string and store a partial character", () => {
    const buf1 = Buffer.alloc(15);
    expect(buf1.write("こんにちは", 0, 3, "utf-8")).toEqual(3);
    expect(buf1.toString("utf8").substring(0, 1)).toEqual("こ"); // Returning characters instead of bytes
  });

  it("should write only the first 3 bytes of a hex string and correctly store the data", () => {
    const buf2 = Buffer.alloc(15);
    expect(buf2.write("68656c6c6f", 0, 3, "hex")).toEqual(3);
    expect(buf2.toString("utf8").substring(0, 3)).toEqual("hel");
  });

  it("should write a UTF-8 string at offset 9 with a length of 12 bytes and store part of it", () => {
    const buf1 = Buffer.alloc(15);
    expect(buf1.write("こんにちは", 9, 12, "utf-8")).toEqual(6);
    expect(buf1.toString("utf8").substring(9, 12)).toEqual("こん");
  });

  it("should write a hex string at offset 9 with a length of 12 bytes and store part of it", () => {
    const buf2 = Buffer.alloc(15);
    expect(buf2.write("68656c6c6f", 9, 12, "hex")).toEqual(5);
    expect(buf2.toString("utf8").substring(9, 12)).toEqual("hel");
  });

  it("should default the writable length to the remaining space when only an offset is given", () => {
    const buf = Buffer.alloc(10);
    expect(buf.write("hello world", 5)).toEqual(5);
    expect(buf.toString()).toEqual("\u0000\u0000\u0000\u0000\u0000hello");
  });

  it("should write nothing when offset equals the buffer's length", () => {
    const buf = Buffer.alloc(4);
    expect(buf.write("x", 4)).toEqual(0);
  });

  it("should throw a RangeError instead of crashing when offset is out of range", () => {
    const buf = Buffer.alloc(4);
    expect(() => {
      buf.write("hello world", 100);
    }).toThrow(RangeError);
  });

  it("should write into a view's actual location, not its backing buffer's start", () => {
    const backing = new ArrayBuffer(64);
    const view = Buffer.from(backing, 40, 10);
    expect(view.write("HELLO")).toEqual(5);
    const full = new Uint8Array(backing);
    expect(Array.from(full.slice(0, 5))).toEqual([0, 0, 0, 0, 0]);
    expect(Array.from(full.slice(40, 45))).toEqual([72, 69, 76, 76, 79]);
  });

  it("should write into a subarray's actual location, not its backing buffer's start", () => {
    const backing = new ArrayBuffer(64);
    const view = Buffer.from(backing).subarray(40, 50);
    expect(view.write("HELLO")).toEqual(5);
    const full = new Uint8Array(backing);
    expect(Array.from(full.slice(0, 5))).toEqual([0, 0, 0, 0, 0]);
    expect(Array.from(full.slice(40, 45))).toEqual([72, 69, 76, 76, 79]);
  });
});

describe("writeBigInt64BE", () => {
  it("should write a 64-bit BigInteger in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeBigInt64BE(0x0102030405060708n)).toEqual(8);
    expect(buf).toEqual(
      Buffer.from([1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0])
    );
  });

  it("should write a 64-bit BigInteger in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeBigInt64BE(0x0102030405060708n, 8)).toEqual(16);
    expect(buf).toEqual(
      Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8])
    );
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.writeBigInt64BE(0x0102030405060708n, 9);
    }).toThrow(RangeError);
  });
});

describe("writeBigInt64LE", () => {
  it("should write a 64-bit BigInteger in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeBigInt64LE(0x0102030405060708n)).toEqual(8);
    expect(buf).toEqual(
      Buffer.from([8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0])
    );
  });

  it("should write a 64-bit BigInteger in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeBigInt64LE(0x0102030405060708n, 8)).toEqual(16);
    expect(buf).toEqual(
      Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1])
    );
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.writeBigInt64LE(0x0102030405060708n, 9);
    }).toThrow(RangeError);
  });
});

describe("writeDoubleBE", () => {
  it("should write a 64-bit Double in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeDoubleBE(123.456)).toEqual(8);
    expect(buf).toEqual(
      Buffer.from([64, 94, 221, 47, 26, 159, 190, 119, 0, 0, 0, 0, 0, 0, 0, 0])
    );
  });

  it("should write a 64-bit Double in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeDoubleBE(123.456, 8)).toEqual(16);
    expect(buf).toEqual(
      Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 64, 94, 221, 47, 26, 159, 190, 119])
    );
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.writeDoubleBE(123.456, 9);
    }).toThrow(RangeError);
  });
});

describe("writeDoubleLE", () => {
  it("should write a 64-bit Double in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeDoubleLE(123.456)).toEqual(8);
    expect(buf).toEqual(
      Buffer.from([119, 190, 159, 26, 47, 221, 94, 64, 0, 0, 0, 0, 0, 0, 0, 0])
    );
  });

  it("should write a 64-bit Double in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(16);
    expect(buf.writeDoubleLE(123.456, 8)).toEqual(16);
    expect(buf).toEqual(
      Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 119, 190, 159, 26, 47, 221, 94, 64])
    );
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.writeDoubleLE(123.456, 9);
    }).toThrow(RangeError);
  });
});

describe("writeFloatBE", () => {
  it("should write a 32-bit Float in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeFloatBE(0xcafebabe)).toEqual(4);
    expect(buf).toEqual(Buffer.from([79, 74, 254, 187, 0, 0, 0, 0]));
  });

  it("should write a 32-bit Float in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeFloatBE(0xcafebabe, 4)).toEqual(8);
    expect(buf).toEqual(Buffer.from([0, 0, 0, 0, 79, 74, 254, 187]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.writeFloatBE(0xcafebabe, 5);
    }).toThrow(RangeError);
  });
});

describe("writeFloatLE", () => {
  it("should write a 32-bit Float in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeFloatLE(0xcafebabe)).toEqual(4);
    expect(buf).toEqual(Buffer.from([187, 254, 74, 79, 0, 0, 0, 0]));
  });

  it("should write a 32-bit Float in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeFloatLE(0xcafebabe, 4)).toEqual(8);
    expect(buf).toEqual(Buffer.from([0, 0, 0, 0, 187, 254, 74, 79]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.writeFloatLE(0xcafebabe, 5);
    }).toThrow(RangeError);
  });
});

describe("writeInt8", () => {
  it("should write a 8-bit integer at the beginning of the buffer", () => {
    const buf = Buffer.alloc(2);
    expect(buf.writeInt8(0x01)).toEqual(1);
    expect(buf).toEqual(Buffer.from([1, 0]));
  });

  it("should write a 8-bit integer at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(2);
    expect(buf.writeInt8(0x01, 1)).toEqual(2);
    expect(buf).toEqual(Buffer.from([0, 1]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(2);
      buf.writeInt8(0x01, 3);
    }).toThrow(RangeError);
  });
});

describe("writeInt16BE", () => {
  it("should write a 16-bit integer in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeInt16BE(0x0102)).toEqual(2);
    expect(buf).toEqual(Buffer.from([1, 2, 0, 0]));
  });

  it("should write a 16-bit integer in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeInt16BE(0x0102, 2)).toEqual(4);
    expect(buf).toEqual(Buffer.from([0, 0, 1, 2]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.writeInt16BE(0x0102, 3);
    }).toThrow(RangeError);
  });
});

describe("writeInt16LE", () => {
  it("should write a 16-bit integer in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeInt16LE(0x0102)).toEqual(2);
    expect(buf).toEqual(Buffer.from([2, 1, 0, 0]));
  });

  it("should write a 16-bit integer in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeInt16LE(0x0102, 2)).toEqual(4);
    expect(buf).toEqual(Buffer.from([0, 0, 2, 1]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.writeInt16LE(0x0102, 3);
    }).toThrow(RangeError);
  });
});

describe("writeInt32BE", () => {
  it("should write a 32-bit integer in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeInt32BE(0x01020304)).toEqual(4);
    expect(buf).toEqual(Buffer.from([1, 2, 3, 4, 0, 0, 0, 0]));
  });

  it("should write a 32-bit integer in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeInt32BE(0x01020304, 4)).toEqual(8);
    expect(buf).toEqual(Buffer.from([0, 0, 0, 0, 1, 2, 3, 4]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.writeInt32BE(0x01020304, 5);
    }).toThrow(RangeError);
  });

  it("should write into a view's actual location, not its backing buffer's start", () => {
    const backing = new ArrayBuffer(64);
    const view = Buffer.from(backing, 40, 10);
    expect(view.writeInt32BE(0x11223344, 0)).toEqual(4);
    const full = new Uint8Array(backing);
    expect(Array.from(full.slice(0, 4))).toEqual([0, 0, 0, 0]);
    expect(Array.from(full.slice(40, 44))).toEqual([0x11, 0x22, 0x33, 0x44]);
    expect(view.readInt32BE(0)).toEqual(0x11223344);
  });
});

describe("writeInt32LE", () => {
  it("should write a 32-bit integer in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeInt32LE(0x05060708)).toEqual(4);
    expect(buf).toEqual(Buffer.from([8, 7, 6, 5, 0, 0, 0, 0]));
  });

  it("should write a 32-bit integer in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeInt32LE(0x05060708, 4)).toEqual(8);
    expect(buf).toEqual(Buffer.from([0, 0, 0, 0, 8, 7, 6, 5]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.writeInt32LE(0x05060708, 5);
    }).toThrow(RangeError);
  });
});

describe("writeUInt8", () => {
  it("should write a 8-bit unsigned integer at the beginning of the buffer", () => {
    const buf = Buffer.alloc(2);
    expect(buf.writeUInt8(2)).toEqual(1);
    expect(buf).toEqual(Buffer.from([2, 0]));
  });

  it("should write a 8-bit unsigned integer at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeUInt8(0x3, 0)).toEqual(1);
    expect(buf.writeUInt8(0x4, 1)).toEqual(2);
    expect(buf.writeUInt8(0x23, 2)).toEqual(3);
    expect(buf.writeUInt8(0x42, 3)).toEqual(4);
    expect(buf).toEqual(Buffer.from([3, 4, 35, 66]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(2);
      buf.writeInt8(0x01, 3);
    }).toThrow(RangeError);
  });
});

describe("writeUInt16BE", () => {
  it("should write a 16-bit unsigned integer in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeUInt16BE(0xdead)).toEqual(2);
    expect(buf).toEqual(Buffer.from([222, 173, 0, 0]));
  });

  it("should write a 16-bit unsigned integer in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeUInt16BE(0xbeef, 2)).toEqual(4);
    expect(buf).toEqual(Buffer.from([0, 0, 190, 239]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.writeUInt16BE(0x0102, 3);
    }).toThrow(RangeError);
  });
});

describe("writeUInt16LE", () => {
  it("should write a 16-bit unsigned integer in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeUInt16LE(0xdead)).toEqual(2);
    expect(buf).toEqual(Buffer.from([173, 222, 0, 0]));
  });

  it("should write a 16-bit unsigned integer in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(4);
    expect(buf.writeUInt16LE(0xbeef, 2)).toEqual(4);
    expect(buf).toEqual(Buffer.from([0, 0, 239, 190]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.writeUInt16LE(0x0304, 3);
    }).toThrow(RangeError);
  });
});

describe("writeUInt32BE", () => {
  it("should write a 32-bit unsigned integer in big-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeUInt32BE(0xfeedface)).toEqual(4);
    expect(buf).toEqual(Buffer.from([254, 237, 250, 206, 0, 0, 0, 0]));
  });

  it("should write a 32-bit unsigned integer in big-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeUInt32BE(0xfeedface, 4)).toEqual(8);
    expect(buf).toEqual(Buffer.from([0, 0, 0, 0, 254, 237, 250, 206]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.writeUInt32BE(0x01020304, 5);
    }).toThrow(RangeError);
  });
});

describe("writeUInt32LE", () => {
  it("should write a 32-bit unsigned integer in little-endian format at the beginning of the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeUInt32LE(0xfeedface)).toEqual(4);
    expect(buf).toEqual(Buffer.from([206, 250, 237, 254, 0, 0, 0, 0]));
  });

  it("should write a 32-bit unsigned integer in little-endian format at the specified offset in the buffer", () => {
    const buf = Buffer.alloc(8);
    expect(buf.writeUInt32LE(0x01020304, 4)).toEqual(8);
    expect(buf).toEqual(Buffer.from([0, 0, 0, 0, 4, 3, 2, 1]));
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.writeUInt32LE(0x01020304, 5);
    }).toThrow(RangeError);
  });
});

describe("readBigInt64BE", () => {
  it("should read a 64-bit signed BigInt in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0]);
    expect(buf.readBigInt64BE()).toEqual(0x0102030405060708n);
  });

  it("should read a 64-bit signed BigInt in big-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
    expect(buf.readBigInt64BE(8)).toEqual(0x0102030405060708n);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.readBigInt64BE(9);
    }).toThrow(RangeError);
  });
});

describe("readBigInt64LE", () => {
  it("should read a 64-bit signed BigInt in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    expect(buf.readBigInt64LE()).toEqual(0x0102030405060708n);
  });

  it("should read a 64-bit signed BigInt in little-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1]);
    expect(buf.readBigInt64LE(8)).toEqual(0x0102030405060708n);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.readBigInt64LE(9);
    }).toThrow(RangeError);
  });
});

describe("readDoubleBE", () => {
  it("should read a 64-bit Double in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([
      64, 94, 221, 47, 26, 159, 190, 119, 0, 0, 0, 0, 0, 0, 0, 0,
    ]);
    expect(buf.readDoubleBE()).toBeCloseTo(123.456);
  });

  it("should read a 64-bit Double in big-endian format from the specified offset", () => {
    const buf = Buffer.from([
      0, 0, 0, 0, 0, 0, 0, 0, 64, 94, 221, 47, 26, 159, 190, 119,
    ]);
    expect(buf.readDoubleBE(8)).toBeCloseTo(123.456);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.readDoubleBE(9);
    }).toThrow(RangeError);
  });
});

describe("readDoubleLE", () => {
  it("should read a 64-bit Double in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([
      119, 190, 159, 26, 47, 221, 94, 64, 0, 0, 0, 0, 0, 0, 0, 0,
    ]);
    expect(buf.readDoubleLE()).toBeCloseTo(123.456);
  });

  it("should read a 64-bit Double in little-endian format from the specified offset", () => {
    const buf = Buffer.from([
      0, 0, 0, 0, 0, 0, 0, 0, 119, 190, 159, 26, 47, 221, 94, 64,
    ]);
    expect(buf.readDoubleLE(8)).toBeCloseTo(123.456);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(16);
      buf.readDoubleLE(9);
    }).toThrow(RangeError);
  });
});

describe("readFloatBE", () => {
  it("should read a 32-bit Float in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([79, 74, 254, 187, 0, 0, 0, 0]);
    expect(buf.readFloatBE()).toBeCloseTo(0xcafebabe, -4);
  });

  it("should read a 32-bit Float in big-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 79, 74, 254, 187]);
    expect(buf.readFloatBE(4)).toBeCloseTo(0xcafebabe, -4);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.readFloatBE(5);
    }).toThrow(RangeError);
  });
});

describe("readFloatLE", () => {
  it("should read a 32-bit Float in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([187, 254, 74, 79, 0, 0, 0, 0]);
    expect(buf.readFloatLE()).toBeCloseTo(0xcafebabe, -4);
  });

  it("should read a 32-bit Float in little-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 187, 254, 74, 79]);
    expect(buf.readFloatLE(4)).toBeCloseTo(0xcafebabe, -4);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.readFloatLE(5);
    }).toThrow(RangeError);
  });
});

describe("readInt8", () => {
  it("should read a 8-bit integer from the beginning of the buffer", () => {
    const buf = Buffer.from([1, 0]);
    expect(buf.readInt8()).toEqual(0x01);
  });

  it("should read a 8-bit integer from the specified offset", () => {
    const buf = Buffer.from([0, 1]);
    expect(buf.readInt8(1)).toEqual(0x01);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(2);
      buf.readInt8(3);
    }).toThrow(RangeError);
  });
});

describe("readInt16BE", () => {
  it("should read a 16-bit integer in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([1, 2, 0, 0]);
    expect(buf.readInt16BE()).toEqual(0x0102);
  });

  it("should read a 16-bit integer in big-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 1, 2]);
    expect(buf.readInt16BE(2)).toEqual(0x0102);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.readInt16BE(3);
    }).toThrow(RangeError);
  });
});

describe("readInt16LE", () => {
  it("should read a 16-bit integer in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([2, 1, 0, 0]);
    expect(buf.readInt16LE()).toEqual(0x0102);
  });

  it("should read a 16-bit integer in little-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 2, 1]);
    expect(buf.readInt16LE(2)).toEqual(0x0102);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.readInt16LE(3);
    }).toThrow(RangeError);
  });
});

describe("readInt32BE", () => {
  it("should read a 32-bit integer in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([1, 2, 3, 4, 0, 0, 0, 0]);
    expect(buf.readInt32BE()).toEqual(0x01020304);
  });

  it("should read a 32-bit integer in big-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 1, 2, 3, 4]);
    expect(buf.readInt32BE(4)).toEqual(0x01020304);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.readInt32BE(5);
    }).toThrow(RangeError);
  });
});

describe("readInt32LE", () => {
  it("should read a 32-bit integer in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([8, 7, 6, 5, 0, 0, 0, 0]);
    expect(buf.readInt32LE()).toEqual(0x05060708);
  });

  it("should read a 32-bit integer in little-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 8, 7, 6, 5]);
    expect(buf.readInt32LE(4)).toEqual(0x05060708);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.readInt32LE(5);
    }).toThrow(RangeError);
  });
});

describe("readUInt8", () => {
  it("should read an 8-bit unsigned integer from the beginning of the buffer", () => {
    const buf = Buffer.from([2, 0]);
    expect(buf.readUInt8()).toEqual(2);
  });

  it("should read an 8-bit unsigned integer from the specified offset", () => {
    const buf = Buffer.from([3, 4, 35, 66]);
    expect(buf.readUInt8(0)).toEqual(0x3);
    expect(buf.readUInt8(1)).toEqual(0x4);
    expect(buf.readUInt8(2)).toEqual(0x23);
    expect(buf.readUInt8(3)).toEqual(0x42);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(2);
      buf.readUInt8(3);
    }).toThrow(RangeError);
  });
});

describe("readUInt16BE", () => {
  it("should read a 16-bit unsigned integer in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([222, 173, 0, 0]);
    expect(buf.readUInt16BE()).toEqual(0xdead);
  });

  it("should read a 16-bit unsigned integer in big-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 190, 239]);
    expect(buf.readUInt16BE(2)).toEqual(0xbeef);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.readUInt16BE(3);
    }).toThrow(RangeError);
  });
});

describe("readUInt16LE", () => {
  it("should read a 16-bit unsigned integer in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([173, 222, 0, 0]);
    expect(buf.readUInt16LE()).toEqual(0xdead);
  });

  it("should read a 16-bit unsigned integer in little-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 239, 190]);
    expect(buf.readUInt16LE(2)).toEqual(0xbeef);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(4);
      buf.readUInt16LE(3);
    }).toThrow(RangeError);
  });
});

describe("readUInt32BE", () => {
  it("should read a 32-bit unsigned integer in big-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([254, 237, 250, 206, 0, 0, 0, 0]);
    expect(buf.readUInt32BE()).toEqual(0xfeedface);
  });

  it("should read a 32-bit unsigned integer in big-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 254, 237, 250, 206]);
    expect(buf.readUInt32BE(4)).toEqual(0xfeedface);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.readUInt32BE(5);
    }).toThrow(RangeError);
  });
});

describe("readUInt32LE", () => {
  it("should read a 32-bit unsigned integer in little-endian format from the beginning of the buffer", () => {
    const buf = Buffer.from([206, 250, 237, 254, 0, 0, 0, 0]);
    expect(buf.readUInt32LE()).toEqual(0xfeedface);
  });

  it("should read a 32-bit unsigned integer in little-endian format from the specified offset", () => {
    const buf = Buffer.from([0, 0, 0, 0, 4, 3, 2, 1]);
    expect(buf.readUInt32LE(4)).toEqual(0x01020304);
  });

  it("should throw a RangeError if the offset is out of bounds", () => {
    expect(() => {
      const buf = Buffer.alloc(8);
      buf.readUInt32LE(5);
    }).toThrow(RangeError);
  });
});

describe("Blob class", () => {
  it("should construct a new Blob object with the provided data and options", () => {
    const blobData = ["Hello, world!"];
    const blobOptions = { type: "text/plain" };
    const blob = new Blob(blobData, blobOptions);

    expect(blob.size).toEqual(blobData[0].length);
    expect(blob.type).toEqual(blobOptions.type);
  });

  it("should create a Blob with default type if options.type is not provided", () => {
    const blobData = ["Hello, world!"];
    const blob = new Blob(blobData);

    expect(blob.size).toEqual(blobData[0].length);
    expect(blob.type).toEqual("");
  });

  it("should create a Blob with an empty array if no data is provided", () => {
    // @ts-ignore
    const blob = new Blob();

    expect(blob.size).toEqual(0);
    expect(blob.type).toEqual("");
  });

  it("should handle line endings properly", async () => {
    const text = "This\r\n is a \ntest\r\n string";

    // @ts-ignore
    const blob = new Blob([text], {
      // @ts-ignore
      endings: "native",
    });

    expect(blob.type).toEqual("");
    if (process.platform != "win32") {
      expect(blob.size < text.length).toBeTruthy();
      expect(await blob.text()).toEqual(text.replace(/\r\n/g, "\n"));
    }
  });

  it("should return an ArrayBuffer with the arrayBuffer() method", async () => {
    const blobData = ["Hello, world!"];
    const blob = new Blob(blobData, { type: "text/plain" });

    const arrayBuffer = await blob.arrayBuffer();

    expect(arrayBuffer).toBeInstanceOf(ArrayBuffer);
  });

  it("should return an Uint8Array with the bytes() method", async () => {
    const blobData = ["Hello, world!"];
    const blob = new Blob(blobData, { type: "text/plain" });

    const bytes = await blob.bytes();

    expect(bytes).toBeInstanceOf(Uint8Array);
  });

  it("should return a DataView with the slice method", () => {
    const blobData = ["Hello, world!"];
    const blob = new Blob(blobData, { type: "text/plain" });

    const slicedBlob = blob.slice(0, 5, "text/plain");

    expect(slicedBlob instanceof Blob).toBeTruthy();
    expect(slicedBlob.size).toEqual(5);
    expect(slicedBlob.type).toEqual("text/plain");
  });

  it("can read a blob as a text stream", async () => {
    const blob = new Blob(["hello 👋"]);
    const reader = blob.textStream().getReader();

    const first = await reader.read();
    const second = await reader.read();

    expect(first).toStrictEqual({ value: "hello 👋", done: false });
    expect(second).toStrictEqual({ value: undefined, done: true });
  });

  it("closes an empty blob text stream without a chunk", async () => {
    const reader = new Blob().textStream().getReader();

    await expect(reader.read()).resolves.toStrictEqual({
      value: undefined,
      done: true,
    });
  });
});

describe("Buffer.fill", () => {
  it("fills the whole buffer with a number", () => {
    const buffer = Buffer.alloc(4);
    expect(buffer.fill(1).toString("hex")).toEqual("01010101");
    expect(buffer.fill(0).toString("hex")).toEqual("00000000");
  });

  it("masks the number to a byte", () => {
    expect(Buffer.alloc(2).fill(256).toString("hex")).toEqual("0000");
    expect(Buffer.alloc(2).fill(-1).toString("hex")).toEqual("ffff");
    expect(Buffer.alloc(2).fill(1.5).toString("hex")).toEqual("0101");
  });

  it("repeats and truncates a string", () => {
    expect(Buffer.alloc(5).fill("ab").toString()).toEqual("ababa");
    expect(Buffer.alloc(4).fill("abcde").toString()).toEqual("abcd");
  });

  it("respects offset and end and returns the buffer", () => {
    const buffer = Buffer.alloc(4);
    expect(buffer.fill(1, 1, 3)).toBe(buffer);
    expect(buffer.toString("hex")).toEqual("00010100");
  });

  it("clamps an offset past the end but refuses an end past the length", () => {
    expect(Buffer.alloc(4).fill(1, 99).toString("hex")).toEqual("00000000");
    expect(() => Buffer.alloc(4).fill(1, 0, 5)).toThrow(RangeError);
    expect(() => Buffer.alloc(4).fill(1, 1.5)).toThrow(RangeError);
  });

  it("validates the bounds against the byte length, not the property count", () => {
    const buffer = Buffer.alloc(4) as unknown as Record<string, unknown>;
    buffer.extra = 1;
    expect(() => (buffer as unknown as Uint8Array).fill(1, 0, 5)).toThrow(
      RangeError
    );
  });

  it("fills with zeros for no argument, null, undefined and false", () => {
    expect(Buffer.alloc(2).fill().toString("hex")).toEqual("0000");
    expect(Buffer.alloc(2).fill(null).toString("hex")).toEqual("0000");
    expect(Buffer.alloc(2).fill(undefined).toString("hex")).toEqual("0000");
    expect(Buffer.alloc(2).fill(false).toString("hex")).toEqual("0000");
  });

  it("fills with one for true", () => {
    expect(Buffer.alloc(2).fill(true).toString("hex")).toEqual("0101");
  });

  it("fills with zeros for an empty string but rejects an empty buffer", () => {
    expect(Buffer.alloc(2).fill("").toString("hex")).toEqual("0000");
    expect(() => Buffer.alloc(2).fill(Buffer.alloc(0))).toThrow(TypeError);
    expect(() => Buffer.alloc(2).fill(new Uint8Array(0))).toThrow(TypeError);
  });

  it("accepts the encoding in place of the offset or the end", () => {
    expect(Buffer.alloc(2).fill("62", "hex").toString("hex")).toEqual("6262");
    expect(Buffer.alloc(2).fill("62", 0, "hex").toString("hex")).toEqual(
      "6262"
    );
    expect(Buffer.alloc(2).fill("62", 0, 2, "hex").toString("hex")).toEqual(
      "6262"
    );
  });

  it("does not read a string offset as an encoding when filling with a number", () => {
    expect(() => Buffer.alloc(2).fill(1, "hex" as unknown as number)).toThrow(
      TypeError
    );
  });
});

describe("File class", () => {
  it("should construct a new File", () => {
    const file = new File(["Hello, world!"], "hello.txt", {
      type: "text/plain",
    });

    expect(file.size).toBe(13);
    expect(file.type).toBe("text/plain");
    expect(file.name).toBe("hello.txt");
  });

  it("should return the correct lastModified date", () => {
    const fileWithDate = new File([], "file.bin", {
      lastModified: new Date(Date.UTC(2017, 1, 1, 0, 0, 0, 0)).getTime(),
    });
    expect(fileWithDate.lastModified).toBe(1485907200000);
  });

  it("has a name", () => {
    const file = new File(["file content"], "example.txt");
    expect(file.name).toBe("example.txt");
  });

  it("has content", () => {
    const file = new File(["file content"], "example.txt");
    expect(file.size).toBeGreaterThan(0);
  });

  it("has a size", () => {
    const file = new File(["file content"], "example.txt");
    expect(file.size).toBeGreaterThan(0);
  });

  it("has a type", () => {
    const file = new File(["file content"], "example.txt", {
      type: "text/plain",
    });
    expect(file.type).toBe("text/plain");
  });

  it("has last modified date", () => {
    const file = new File(["file content"], "example.txt");
    const now = new Date();
    expect(file.lastModified * 0.9999).toBeLessThanOrEqual(now.getTime());
  });

  it("can slice file", () => {
    const file = new File(["file content"], "example.txt");
    const slice = file.slice(0, 5);
    expect(slice).toBeInstanceOf(Blob);
    expect(slice.size).toBe(5);
  });

  it("can read file as text", async () => {
    const file = new File(["file content"], "example.txt");
    const text = await file.text();
    expect(text).toBe("file content");
  });

  it("can read file as arrayBuffer", async () => {
    const file = new File([1, 2, 3, 4] as any, "example.txt");
    const arrayBuffer = await file.arrayBuffer();
    const uint8Array = new Uint8Array(arrayBuffer);
    expect(Array.from(uint8Array)).toStrictEqual([49, 50, 51, 52]);
    expect(uint8Array.length).toBe(4);
  });

  it("is an instance of Blob", () => {
    const file = new File(["file content"], "example.txt");
    expect(file).toBeInstanceOf(Blob);
  });
});

describe("indexOf", () => {
  it("should find a string needle", () => {
    const buffer = Buffer.from("abcabc");
    expect(buffer.indexOf("b")).toEqual(1);
    expect(buffer.indexOf("bc")).toEqual(1);
    expect(buffer.indexOf("b", 2)).toEqual(4);
    expect(buffer.indexOf("z")).toEqual(-1);
  });

  it("should find a buffer needle", () => {
    const buffer = Buffer.from("abcabc");
    expect(buffer.indexOf(Buffer.from("ca"))).toEqual(2);
    expect(buffer.indexOf(Buffer.from("zz"))).toEqual(-1);
  });

  it("should find a number needle", () => {
    expect(Buffer.from([1, 2, 3]).indexOf(2)).toEqual(1);
    expect(Buffer.from([1, 2, 3]).indexOf(4)).toEqual(-1);
  });

  it("should honour a negative byte offset", () => {
    expect(Buffer.from("abcabc").indexOf("b", -2)).toEqual(4);
  });

  it("should return 0 for an empty needle", () => {
    expect(Buffer.from("abcabc").indexOf("")).toEqual(0);
    expect(Buffer.from("abcabc").indexOf("", 3)).toEqual(3);
  });

  it("should read a string offset as the encoding", () => {
    expect(Buffer.from("6262", "hex").indexOf("62", "hex")).toEqual(0);
    expect(Buffer.from("6262", "hex").indexOf("63", "hex")).toEqual(-1);
  });

  it("should treat an explicit undefined offset as no offset", () => {
    expect(Buffer.from("abcabc").indexOf("b", undefined)).toEqual(1);
  });

  it("should treat a NaN offset as the start", () => {
    expect(Buffer.from("abcb").indexOf("b", NaN)).toEqual(1);
  });

  it("should accept an explicit undefined encoding", () => {
    expect(Buffer.from("abcb").indexOf("b", 0, undefined)).toEqual(1);
  });

  it("should refuse a plain array needle", () => {
    expect(() =>
      Buffer.from("abcabc").indexOf([98] as unknown as number)
    ).toThrow(TypeError);
  });
});

describe("lastIndexOf", () => {
  it("should find the last occurrence", () => {
    const buffer = Buffer.from("abcabc");
    expect(buffer.lastIndexOf("b")).toEqual(4);
    expect(buffer.lastIndexOf("b", 3)).toEqual(1);
    expect(buffer.lastIndexOf(Buffer.from("ab"))).toEqual(3);
    expect(buffer.lastIndexOf("z")).toEqual(-1);
  });

  it("should return -1 when a negative offset falls before the start", () => {
    expect(Buffer.from("abab").lastIndexOf("a", -100)).toEqual(-1);
    expect(Buffer.from("abab").lastIndexOf("a", -1)).toEqual(2);
  });

  it("should treat an explicit undefined offset as no offset", () => {
    expect(Buffer.from("abab").lastIndexOf("a", undefined)).toEqual(2);
  });

  it("should search the whole buffer for a NaN offset", () => {
    expect(Buffer.from("abcb").lastIndexOf("b", NaN)).toEqual(3);
  });

  it("should accept an explicit undefined encoding", () => {
    expect(Buffer.from("abcb").lastIndexOf("b", 3, undefined)).toEqual(3);
    expect(Buffer.from("abcb").lastIndexOf("b", 0, undefined)).toEqual(-1);
  });

  it("should clamp an offset past the end", () => {
    expect(Buffer.from("abab").lastIndexOf("a", 100)).toEqual(2);
  });

  it("should refuse a plain array needle", () => {
    expect(() =>
      Buffer.from("abab").lastIndexOf([97] as unknown as number)
    ).toThrow(TypeError);
  });
});

describe("includes", () => {
  it("should report whether the needle is present", () => {
    const buffer = Buffer.from("abcabc");
    expect(buffer.includes("bc")).toEqual(true);
    expect(buffer.includes(Buffer.from("bc"))).toEqual(true);
    expect(buffer.includes("zz")).toEqual(false);
    expect(buffer.includes(Buffer.from("zz"))).toEqual(false);
  });

  it("should search from the given byte offset", () => {
    expect(Buffer.from("abcabc").includes("b", 2)).toEqual(true);
    expect(Buffer.from("abcabc").includes("b", 5)).toEqual(false);
  });

  it("should accept an explicit undefined encoding", () => {
    expect(Buffer.from("abcb").includes("b", 0, undefined)).toEqual(true);
  });

  it("should refuse a missing or array needle", () => {
    expect(() =>
      Buffer.from("abcabc").includes(undefined as unknown as string)
    ).toThrow(TypeError);
    expect(() =>
      Buffer.from("abcabc").includes([98] as unknown as number)
    ).toThrow(TypeError);
  });
});
