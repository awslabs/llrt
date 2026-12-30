import net from "node:net";
import zlib from "node:zlib";
import { platform } from "node:os";

const PAYLOAD = "llrt decompress ".repeat(256);
const COMPRESSED = zlib.brotliCompressSync(Buffer.from(PAYLOAD));
const COMPRESS: Record<string, (data: Buffer) => Buffer> = {
  br: zlib.brotliCompressSync,
  deflate: zlib.deflateSync,
  gzip: zlib.gzipSync,
  zstd: zlib.zstdCompressSync,
};

let server: net.Server;
let origin: string;

beforeAll((done) => {
  server = net.createServer((socket) => {
    let data = "";
    socket.on("error", () => {});
    socket.on("data", (chunk) => {
      data += chunk.toString();
      if (!data.includes("\r\n\r\n")) return;
      const path = data.split(" ", 2)[1];
      if (path === "/br") {
        socket.write(
          "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\n" +
            `Content-Encoding: br\r\nContent-Length: ${COMPRESSED.length}\r\n\r\n`
        );
        socket.write(COMPRESSED);
      } else if (path.startsWith("/slow/")) {
        const encoding = path.slice("/slow/".length);
        const body = COMPRESS[encoding](Buffer.from(PAYLOAD));
        socket.write(
          "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n" +
            `Content-Encoding: ${encoding}\r\nContent-Length: ${body.length}\r\n\r\n`
        );
        const sendFrom = (start: number) => {
          if (start >= body.length) return socket.end();
          socket.write(body.subarray(start, start + 4));
          setTimeout(() => sendFrom(start + 4), 5);
        };
        setTimeout(() => sendFrom(0), 5);
        return;
      } else {
        const sent =
          data.match(/\r\naccept-encoding: ([^\r\n]*)/i)?.[1] ?? "<none>";
        socket.write(
          "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n" +
            `Content-Length: ${sent.length}\r\n\r\n${sent}`
        );
      }
      socket.end();
    });
  });
  server.listen(() => {
    const { address, port } = server.address() as net.AddressInfo;
    const host = platform() === "win32" ? "localhost" : address;
    origin = `http://${host}:${port}`;
    done();
  });
});

afterAll(() => {
  server?.close();
});

const isCompressed = (bytes: ArrayBuffer | Uint8Array) => {
  const view = new Uint8Array(bytes);
  return (
    view.length === COMPRESSED.length &&
    view.every((byte, i) => byte === COMPRESSED[i])
  );
};

describe("fetch body that arrives a few bytes at a time", () => {
  Object.keys(COMPRESS).forEach((encoding) => {
    it(`iterates over the whole ${encoding} body`, async () => {
      const res = await fetch(`${origin}/slow/${encoding}`);
      const chunks: Uint8Array[] = [];
      for await (const chunk of res.body as any) {
        expect(chunk.length).toBeGreaterThan(0);
        chunks.push(chunk);
      }
      expect(Buffer.concat(chunks).toString()).toBe(PAYLOAD);
    });

    it(`reads the whole ${encoding} body with a reader`, async () => {
      const res = await fetch(`${origin}/slow/${encoding}`);
      const reader = res.body!.getReader();
      const chunks: Uint8Array[] = [];
      for (let r = await reader.read(); !r.done; r = await reader.read()) {
        expect(r.value.length).toBeGreaterThan(0);
        chunks.push(r.value);
      }
      expect(Buffer.concat(chunks).toString()).toBe(PAYLOAD);
    });

    it(`reads the whole ${encoding} body of a clone`, async () => {
      const res = await fetch(`${origin}/slow/${encoding}`);
      const clone = res.clone();
      expect(await res.text()).toBe(PAYLOAD);
      expect(await clone.text()).toBe(PAYLOAD);
    });
  });
});

describe("fetch decompress option", () => {
  it("decodes Content-Encoding by default and drops stale headers", async () => {
    const res = await fetch(`${origin}/br`);
    expect(await res.text()).toBe(PAYLOAD);
    expect(res.headers.get("content-encoding")).toBeNull();
    expect(res.headers.get("content-length")).toBeNull();
  });

  it("returns the body as sent when decompress is false", async () => {
    const res = await fetch(`${origin}/br`, { decompress: false });
    expect(res.headers.get("content-encoding")).toBe("br");
    expect(res.headers.get("content-length")).toBe(`${COMPRESSED.length}`);
    expect(isCompressed(await res.arrayBuffer())).toBe(true);
  });

  it("streams the body as sent when decompress is false", async () => {
    const res = await fetch(`${origin}/br`, { decompress: false });
    const reader = res.body!.getReader();
    const chunks: Uint8Array[] = [];
    for (let r = await reader.read(); !r.done; r = await reader.read()) {
      chunks.push(r.value);
    }
    expect(isCompressed(Buffer.concat(chunks))).toBe(true);
  });

  it("applies decompress from the init when given a Request", async () => {
    // The AWS SDK's fetch handler calls fetch(new Request(...), init).
    const res = await fetch(new Request(`${origin}/br`), {
      decompress: false,
    });
    expect(isCompressed(await res.arrayBuffer())).toBe(true);
  });

  it("honors decompress set on a Request, as the SDK handler needs", async () => {
    const req = new Request(`${origin}/br`, { decompress: false });
    expect(req.decompress).toBe(false);
    const res = await fetch(req);
    expect(res.headers.get("content-encoding")).toBe("br");
    expect(isCompressed(await res.arrayBuffer())).toBe(true);
  });

  it("sends the default Accept-Encoding only when decompressing", async () => {
    const res = await fetch(`${origin}/echo`);
    expect(await res.text()).toBe("zstd, br, gzip, deflate");

    const raw = await fetch(`${origin}/echo`, { decompress: false });
    expect(await raw.text()).toBe("<none>");
  });

  it("keeps an explicit Accept-Encoding when decompress is false", async () => {
    const res = await fetch(`${origin}/echo`, {
      decompress: false,
      headers: { "accept-encoding": "gzip" },
    });
    expect(await res.text()).toBe("gzip");
  });
});
